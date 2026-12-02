#!/usr/bin/env python3
"""Capture exact-pin, stock headless Native Switch evidence. Does not build."""
import argparse
import importlib.util
import json
import sys
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parent
MATRIX = ROOT / 'carousel-audit/matrix'
sys.path.insert(0, str(MATRIX / 'tools'))
from gallery_transport import require
from native_runtime import digest, focused
from render_helpers import capture, find, layout, node, settle

spec = importlib.util.spec_from_file_location('carousel_pins', MATRIX / 'matrix.py')
reference = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reference)
SHOW = 'switch-demo-show'
THEME = 'switch-demo-theme'
RTL = 'switch-demo-rtl'
LARGE = 'switch-demo-large-text'
SCROLL = 'switch-demo-scroll'
PLAIN, SELECTED_ICON, BOTH_ICONS, DISABLED_OFF, DISABLED_ON = (
    'switch-demo-plain', 'switch-demo-selected-icon', 'switch-demo-both-icons',
    'switch-demo-disabled-off', 'switch-demo-disabled-on')
LABELS = {
    PLAIN: '通知', SELECTED_ICON: '相機', BOTH_ICONS: '在行動網路上同步專案資料與附件',
    DISABLED_OFF: '位置存取', DISABLED_ON: '自動備份',
}
NAMES = {**LABELS, BOTH_ICONS: '行動網路同步'}
WIDE = (960, 804)
COMPACT = (320, 960)


def checked(frame, stable_id):
    item = node(frame, stable_id)
    for key in ('checked', 'selected'):
        if type(item.get(key)) is bool:
            return item[key]
    raise RuntimeError('switch checked state missing: ' + stable_id)


def select_control(app, frame, stable_id, wanted):
    if checked(frame, stable_id) != wanted:
        app.activate(stable_id)
        frame = settle(app)
    require(checked(frame, stable_id) is wanted, 'switch state differs: ' + stable_id)
    return frame


def switch_info(frame, stable_id, want_checked, disabled):
    item = node(frame, stable_id)
    require(item.get('role', '').lower() == 'switch', 'switch role differs: ' + stable_id)
    require(item.get('name') == NAMES[stable_id], 'switch accessible name differs: ' + stable_id)
    require(checked(frame, stable_id) is want_checked, 'checked state differs: ' + stable_id)
    require(item.get('disabled') is disabled, 'disabled state differs: ' + stable_id)
    measured = layout(frame, stable_id)
    bounds = measured['bounds']
    require(bounds['width'] >= 48 and bounds['height'] >= 48, 'switch target below 48 dp: ' + stable_id)
    label_id = stable_id + '-label'
    label = node(frame, label_id)
    require(label.get('text') == LABELS[stable_id], 'visible label differs: ' + stable_id)
    label_bounds = layout(frame, label_id)['bounds']
    require(label_bounds['width'] > 0 and label_bounds['height'] > 0, 'visible label missing: ' + stable_id)
    icon = find(frame, stable_id + '-icon')[1]
    require((icon is not None) is (stable_id != PLAIN), 'icon mode differs: ' + stable_id)
    if icon is not None:
        icon_bounds = layout(frame, stable_id + '-icon')['bounds']
        require(icon_bounds['width'] > 0 and icon_bounds['height'] > 0, 'switch icon is empty: ' + stable_id)
    else:
        icon_bounds = None
    return {'id': stable_id, 'role': item['role'], 'name': item['name'],
            'checked': want_checked, 'disabled': disabled, 'bounds': bounds,
            'label_bounds': label_bounds, 'icon_bounds': icon_bounds, 'clip': measured['clip']}


def verify_all(frame, expected=(False, True, False, False, True)):
    group = node(frame, SCROLL)
    require(group.get('role', '').lower() == 'group' and group.get('name') == '裝置設定',
            'named Switch group semantics differ')
    values = [
        switch_info(frame, stable_id, expected[index], index >= 3)
        for index, stable_id in enumerate((PLAIN, SELECTED_ICON, BOTH_ICONS, DISABLED_OFF, DISABLED_ON))
    ]
    return {'id': SCROLL, 'role': group['role'], 'name': group['name'], 'switches': values}


def focus_to(app, stable_id):
    trace = []
    for _ in range(36):
        if focused(app.dom()) == stable_id:
            return trace
        app.key('tab')
        current = focused(app.dom())
        trace.append(current)
        if current == stable_id:
            return trace
    raise RuntimeError('Tab did not reach ' + stable_id + ': ' + repr(trace))


def take(app, plan, label, frame):
    shot = capture(app, plan, label, frame=frame)
    frame_name = label + '.json'
    (plan.out / frame_name).write_text(json.dumps(frame, indent=2, ensure_ascii=False) + '\n')
    return {'screenshot': shot, 'frame': frame_name, 'focus': focused(frame)}


def open_demo(app):
    frame = settle(app)
    require(node(frame, SHOW), 'Switch Gallery entry is missing from the default section')
    app.activate(SHOW)
    frame = settle(app)
    require(node(frame, SCROLL), 'Switch Gallery group did not render')
    return frame


def prepare_profile(app, frame, dark, rtl, large):
    for stable_id, value in ((THEME, dark), (RTL, rtl), (LARGE, large)):
        if checked(frame, stable_id) != value:
            app.activate(stable_id)
            frame = settle(app)
        require(checked(frame, stable_id) is value, 'Gallery profile control differs: ' + stable_id)
    return frame


def capture_profile(args, label, size, dark, rtl, large):
    folder = args.out / label
    folder.mkdir()
    (folder / 'logs').mkdir()
    plan = SimpleNamespace(gallery=str(args.gallery), cli=str(args.cli), out=folder, logs=folder / 'logs')
    with reference.launch(plan, label, *size) as app:
        frame = open_demo(app)
        frame = prepare_profile(app, frame, dark, rtl, large)
        initial = verify_all(frame)
        clip = layout(frame, SCROLL)['clip']
        require(all(reference.same_box(clip, item['bounds']) for item in initial['switches']),
                'a Switch row is clipped by the Gallery scroll region')
        captures = {}
        focus_trace = focus_to(app, PLAIN)
        frame = settle(app)
        require(focused(frame) == PLAIN, 'unchecked plain Switch did not receive keyboard focus')
        captures['initial_focused'] = take(app, plan, label + '-initial-focused', frame)

        # Space changes the focused Switch through the public Native input path.
        app.key('space')
        frame = settle(app)
        selected = verify_all(frame, (True, True, False, False, True))
        require(focused(frame) == PLAIN, 'Space activation moved Switch focus')
        captures['plain_checked'] = take(app, plan, label + '-plain-checked', frame)
        app.key('space')
        frame = settle(app)
        restored = verify_all(frame)
        require(focused(frame) == PLAIN, 'Space restore moved Switch focus')

        focus_trace.extend(focus_to(app, BOTH_ICONS))
        frame = settle(app)
        require(focused(frame) == BOTH_ICONS, 'long-label Switch did not receive keyboard focus')
        # Walk past the remaining controls. Disabled Switch IDs must never gain focus.
        tab_trace = []
        for _ in range(8):
            app.key('tab')
            current = focused(app.dom())
            tab_trace.append(current)
        require(DISABLED_OFF not in tab_trace and DISABLED_ON not in tab_trace,
                'Tab focus entered a disabled Switch')

        compact_geometry = None
        compact_group = None
        if rtl and large:
            frame = settle(app)
            compact_group = verify_all(frame)
            long_switch = compact_group['switches'][2]
            require(long_switch['name'] == '行動網路同步'
                    and long_switch['label_bounds']['height'] >= 96,
                    'long visible label or distinct accessible name is missing at 200%')
            frame = select_control(app, frame, BOTH_ICONS, True)
            compact_group = verify_all(frame, (False, True, True, False, True))
            track = layout(frame, BOTH_ICONS + '-track')['bounds']
            handle = layout(frame, BOTH_ICONS + '-handle')['bounds']
            require(track['x'] + track['width'] < long_switch['label_bounds']['x'],
                    'RTL Switch artwork is not to the left of its label')
            center = handle['x'] + handle['width'] / 2 - track['x']
            require(abs(center - 16.) <= 1., 'checked RTL thumb did not mirror to the track start')
            compact_geometry = {'track': track, 'handle': handle,
                                'handle_center_from_track_left': center,
                                'label': long_switch['label_bounds']}
            captures['compact_long_label_checked'] = take(app, plan, label + '-compact-checked', frame)
        require(app.proc.poll() is None, 'Gallery exited during replay')
    require(app.proc.poll() is not None, 'headless Gallery survived cleanup')
    result = {'profile': label, 'viewport': list(size), 'dark': dark, 'rtl': rtl,
              'text_scale': 2 if large else 1, 'initial': initial,
              'after_keyboard_activation': selected, 'restored': restored,
              'focus_trace': focus_trace, 'disabled_focus_trace': tab_trace,
              'compact_rtl_geometry': compact_geometry, 'compact_group': compact_group,
              'captures': captures, 'process_exited': True,
              'window_samples': plan.window_samples, 'window_errors': plan.window_errors}
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('source', 'source-manifest', 'gallery', 'cli', 'out'):
        parser.add_argument('--' + key, type=Path, required=True)
    for key in ('commit', 'tree', 'parent', 'manifest-sha256', 'gallery-sha256', 'cli-sha256'):
        parser.add_argument('--' + key, required=True)
    args = parser.parse_args()
    for key in ('source', 'source_manifest', 'gallery', 'cli'):
        setattr(args, key, getattr(args, key).resolve(strict=True))
    args.out = args.out.resolve()
    require(not args.out.exists(), 'output already exists')
    pins = reference.check_pins(args)
    args.out.mkdir(mode=0o700, parents=False)
    cases = [
        capture_profile(args, 'wide-light-ltr', WIDE, False, False, False),
        capture_profile(args, 'compact-dark-rtl-200', COMPACT, True, True, True),
    ]
    require(reference.check_pins(args) == pins, 'source or stock binary changed during replay')
    report = {'pins': pins, 'cases': cases,
              'limits': ['headless Native input and saved DOM do not prove physical touch or spoken screen-reader output',
                         'the helper checks Native semantic DOM and keyboard input, not the browser accessibility tree',
                         'drag-release behavior is not exercised by this keyboard and activation protocol',
                         'forced-colors behavior needs its separate Browser evidence',
                         'source and executable digests also need a separate stock build receipt']}
    (args.out / 'report.json').write_text(json.dumps(report, indent=2, ensure_ascii=False) + '\n')
    (args.out / 'SHA256SUMS').write_text(''.join(
        f'{digest(path)}  {path.relative_to(args.out).as_posix()}\n'
        for path in sorted(args.out.rglob('*')) if path.is_file() and path.name != 'SHA256SUMS'))
    print(json.dumps({'status': 'PASS', 'profiles': len(cases)}))


if __name__ == '__main__':
    main()
