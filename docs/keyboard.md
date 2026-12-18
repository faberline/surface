# Keyboard activation

## One activation per held key

Holding `Enter` or `Space` activates a control once. A repeat never sends a
second press.

- Every activatable Material builder calls
  `View::suppress_repeated_activation`, so a held `Enter` acts once.
- `View::on_press` in application code keeps its old `Enter` behaviour:
  repeats activate again unless the view opts in. This keeps the imported API
  compatible.
- A held `Space` acts once on every control, with or without the opt-in.
- Text inputs keep their normal repeat behaviour.

## Space activates on key up

Decision (issue #448, 2026-12-17): `Space` activates when the key goes up.
`Enter` still activates when the key goes down.

Reason: native buttons, the web platform and Jetpack Compose activate on
`Space` release. The user can cancel a press by moving focus before the
release. `Enter` is the "submit now" key and native buttons act on key down.

The press ripple (#10) already starts on key down, holds, and fades on key
up. With this decision `Space` activates at the same moment as the fade, as a
pointer press does.

A held `Space` does **not** activate when, before the release:

- focus moves (also when it moves away and back);
- the window or app loses focus (`Event::Blur`);
- `Event::Cancel` (`Escape`) or a pointer press arrives;
- the focus scope changes, for example a modal opens or closes;
- the control is removed, disabled, or bound to another press message.

## Host contract

A host calls `Runtime::key`, then `Runtime::dispatch(Event::Activate)` when
`key` returns `false`, as before. For a held `Space`, `Activate` is kept until
the release. The host must call `Runtime::key_released`,
`Runtime::release_key` or `Runtime::try_release_key` on key up.
`try_release_key` is the same release and also returns an activation error.
`Event::Activate` without a held `Space`, `Runtime::activate` and
accessibility press act at once.

A session replay records the release activation as an `Activate` step.

## What keeps key down

A key handler of the application or of a component (`View::on_key`,
`on_key_focus_navigation`, shortcuts) receives the key down and decides
itself. An example is opening the value editor of a Material scroll wheel.
