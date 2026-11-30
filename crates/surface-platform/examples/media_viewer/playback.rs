use block2::RcBlock;
use objc2::{
    rc::Retained,
    runtime::{Bool, NSObjectProtocol, ProtocolObject},
};
use objc2_av_foundation::{
    AVPlayer, AVPlayerItem, AVPlayerItemDidPlayToEndTimeNotification,
    AVPlayerItemFailedToPlayToEndTimeNotification, AVPlayerItemStatus,
};
use objc2_core_media::CMTime;
use objc2_foundation::{
    NSNotification, NSNotificationCenter, NSOperationQueue, NSRunLoop, NSRunLoopCommonModes,
    NSTimer,
};
use std::{
    ptr::NonNull,
    sync::mpsc::{self, Receiver, Sender},
};
use surface_platform::WakeHandle;

enum Event {
    Ended(u64),
    Failed(u64),
    SeekDone(u64, bool),
}

struct ItemObservers {
    center: Retained<NSNotificationCenter>,
    tokens: [Retained<ProtocolObject<dyn NSObjectProtocol>>; 2],
}

impl ItemObservers {
    fn new(item: &AVPlayerItem, session: u64, events: &Sender<Event>, wake: &WakeHandle) -> Self {
        let center = NSNotificationCenter::defaultCenter();
        let queue = NSOperationQueue::mainQueue();
        // SAFETY: These constants are valid notification names.
        let names = unsafe {
            [
                (AVPlayerItemDidPlayToEndTimeNotification, false),
                (AVPlayerItemFailedToPlayToEndTimeNotification, true),
            ]
        };
        let tokens = names.map(|(name, failed)| {
            let events = events.clone();
            let wake = wake.clone();
            let callback = RcBlock::new(move |_: NonNull<NSNotification>| {
                let event = if failed {
                    Event::Failed(session)
                } else {
                    Event::Ended(session)
                };
                if events.send(event).is_ok() {
                    wake.wake();
                }
            });
            // SAFETY: The filter is the live player item. The block captures
            // only sendable Rust state. It does not call the player.
            unsafe {
                center.addObserverForName_object_queue_usingBlock(
                    Some(name),
                    Some(item.as_ref()),
                    Some(&queue),
                    &callback,
                )
            }
        });
        Self { center, tokens }
    }
}

impl Drop for ItemObservers {
    fn drop(&mut self) {
        for token in &self.tokens {
            // SAFETY: These tokens came from this notification center.
            unsafe { self.center.removeObserver((**token).as_ref()) };
        }
    }
}

/// Native playback owned by the example's main-thread application.
pub(super) struct Playback {
    player: Option<Retained<AVPlayer>>,
    observers: Option<ItemObservers>,
    timer: Option<Retained<NSTimer>>,
    wake: WakeHandle,
    sender: Sender<Event>,
    events: Receiver<Event>,
    session: u64,
    seek_id: u64,
    seek_in_flight: Option<(u64, f64)>,
    seek_target: Option<f64>,
    play_after_seek: bool,
    playing: bool,
    ended: bool,
    position: f64,
    duration: Option<f64>,
    volume: f64,
    muted: bool,
}

impl Playback {
    pub(super) fn new(wake: WakeHandle) -> Self {
        let (sender, events) = mpsc::channel();
        Self {
            player: None,
            observers: None,
            timer: None,
            wake,
            sender,
            events,
            session: 0,
            seek_id: 0,
            seek_in_flight: None,
            seek_target: None,
            play_after_seek: false,
            playing: false,
            ended: false,
            position: 0.,
            duration: None,
            volume: 1.,
            muted: false,
        }
    }

    pub(super) fn set_player(&mut self, player: Retained<AVPlayer>) {
        self.clear_player();
        self.session = self.session.wrapping_add(1);
        // SAFETY: The example creates and controls the player on the main thread.
        let item = unsafe {
            player.setVolume(self.volume as f32);
            player.setMuted(self.muted);
            player.currentItem()
        };
        self.observers = item
            .as_deref()
            .map(|item| ItemObservers::new(item, self.session, &self.sender, &self.wake));
        self.player = Some(player);
        self.poll();
    }

    pub(super) fn pause(&mut self) {
        self.playing = false;
        self.play_after_seek = false;
        if let Some(player) = &self.player {
            // SAFETY: The player stays on the main thread.
            unsafe { player.pause() };
        }
        self.poll();
    }

    pub(super) fn toggle(&mut self) {
        if self.playing {
            self.pause();
        } else if self.has_player() {
            let replay = self.ended || self.at_end();
            self.playing = true;
            self.play_after_seek = true;
            if replay {
                self.queue_seek(0.);
            }
            self.poll();
        }
    }

    pub(super) fn seek(&mut self, seconds: f64) {
        if let Some(duration) = self.duration.filter(|_| seconds.is_finite()) {
            self.queue_seek(seconds.clamp(0., duration));
            self.poll();
        }
    }

    pub(super) fn set_volume(&mut self, volume: f64) {
        if volume.is_finite() {
            self.volume = volume.clamp(0., 1.);
            if let Some(player) = &self.player {
                // SAFETY: The player stays on the main thread.
                unsafe { player.setVolume(self.volume as f32) };
            }
        }
    }

    pub(super) fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        if let Some(player) = &self.player {
            // SAFETY: The player stays on the main thread.
            unsafe { player.setMuted(self.muted) };
        }
    }

    pub(super) fn poll(&mut self) {
        while let Ok(event) = self.events.try_recv() {
            match event {
                Event::Ended(session) if session == self.session && !self.seeking() => {
                    self.ended = true;
                    self.playing = false;
                    self.play_after_seek = false;
                }
                Event::Failed(session) if session == self.session => self.clear_player(),
                Event::SeekDone(id, finished)
                    if self
                        .seek_in_flight
                        .is_some_and(|(current, _)| current == id) =>
                {
                    self.seek_in_flight = None;
                    if !finished && self.seek_target.is_none() && self.play_after_seek {
                        self.playing = false;
                        self.play_after_seek = false;
                    }
                }
                _ => {}
            }
        }
        let loading = self.sample_player();
        self.start_seek();
        if self.play_after_seek && !self.seeking() {
            self.play_after_seek = false;
            if let Some(player) = &self.player {
                // SAFETY: The player stays on the main thread.
                unsafe { player.play() };
            }
        }
        self.update_timer(loading || self.playing || self.seeking());
    }

    pub(super) fn has_player(&self) -> bool {
        self.player.is_some()
    }

    pub(super) fn playing(&self) -> bool {
        self.playing
    }

    pub(super) fn position(&self) -> f64 {
        self.duration
            .map_or(self.position, |duration| self.position.min(duration))
    }

    pub(super) fn duration(&self) -> Option<f64> {
        self.duration
    }

    pub(super) fn volume(&self) -> f64 {
        self.volume
    }

    pub(super) fn muted(&self) -> bool {
        self.muted
    }

    fn seeking(&self) -> bool {
        self.seek_in_flight.is_some() || self.seek_target.is_some()
    }

    fn at_end(&self) -> bool {
        self.duration.is_some_and(|end| self.position >= end)
    }

    fn queue_seek(&mut self, seconds: f64) {
        self.position = seconds;
        // Returning to the current seek also cancels any queued target.
        self.seek_target = self
            .seek_in_flight
            .is_none_or(|(_, target)| target != seconds)
            .then_some(seconds);
        self.ended = false;
    }

    fn sample_player(&mut self) -> bool {
        let Some(player) = &self.player else {
            return false;
        };
        // SAFETY: This application owns the player on the main thread.
        let item = unsafe { player.currentItem() };
        let Some(item) = item else {
            return false;
        };
        // Only a ready item has meaningful duration and position.
        let status = unsafe { item.status() };
        if status == AVPlayerItemStatus::Failed {
            self.clear_player();
            return false;
        }
        if status != AVPlayerItemStatus::ReadyToPlay {
            return true;
        }
        let duration = unsafe { item.duration().seconds() };
        self.duration = (duration.is_finite() && duration > 0.).then_some(duration);
        if !self.seeking() {
            let position = unsafe { player.currentTime().seconds() };
            if position.is_finite() && position >= 0. {
                self.position = position;
            }
            // A seek to the end can complete after the end notification.
            if self.playing && !self.play_after_seek && self.at_end() {
                self.ended = true;
                self.playing = false;
            }
        }
        false
    }

    fn start_seek(&mut self) {
        if self.seek_in_flight.is_some() {
            return;
        }
        let (Some(player), Some(target)) = (&self.player, self.seek_target.take()) else {
            return;
        };
        self.seek_id = self.seek_id.wrapping_add(1);
        let id = self.seek_id;
        self.seek_in_flight = Some((id, target));
        let sender = self.sender.clone();
        let wake = self.wake.clone();
        let callback = RcBlock::new(move |finished: Bool| {
            if sender.send(Event::SeekDone(id, finished.as_bool())).is_ok() {
                wake.wake();
            }
        });
        // SAFETY: The player stays on the main thread. The callback keeps
        // only sendable Rust state and never calls the player.
        unsafe {
            let time = CMTime::with_seconds(target, 600);
            let tolerance = CMTime::with_seconds(0.05, 600);
            player.seekToTime_toleranceBefore_toleranceAfter_completionHandler(
                time, tolerance, tolerance, &callback,
            );
        }
    }

    fn update_timer(&mut self, needed: bool) {
        if !needed {
            if let Some(timer) = self.timer.take() {
                timer.invalidate();
            }
        } else if self.timer.is_none() {
            let wake = self.wake.clone();
            let callback = RcBlock::new(move |_: NonNull<NSTimer>| wake.wake());
            // SAFETY: The timer is used only on the main run loop. The
            // callback contains a sendable event-loop handle.
            let timer =
                unsafe { NSTimer::timerWithTimeInterval_repeats_block(0.2, true, &callback) };
            unsafe { NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };
            self.timer = Some(timer);
        }
    }

    fn clear_player(&mut self) {
        self.observers = None;
        if let Some(player) = self.player.take() {
            // SAFETY: Player replacement and teardown run on the main thread.
            unsafe { player.pause() };
        }
        self.seek_target = None;
        self.seek_in_flight = None;
        self.playing = false;
        self.play_after_seek = false;
        self.ended = false;
        self.position = 0.;
        self.duration = None;
    }
}

impl Drop for Playback {
    fn drop(&mut self) {
        self.update_timer(false);
        self.clear_player();
    }
}
