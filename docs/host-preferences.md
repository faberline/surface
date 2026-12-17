# Host preferences

The host reports the user's text size, pointer kind and reading direction to
the app. The app decides what to follow. Surface does not change an app's
view by itself.

## Hook

```rust
fn host_preferences_changed(&mut self, preferences: HostPreferences) -> bool {
    self.preferences = preferences;
    true // rebuild the view
}

fn text_scale(&self) -> f32 {
    self.preferences.text_scale.unwrap_or(1.)
}

fn view(&self) -> View<Message> {
    let theme = Theme::light().with_host_preferences(self.preferences);
    // `self.direction` is the app's own setting, if it has one.
    let direction = LayoutDirection::resolve(self.direction, self.preferences);
    // ...
}
```

The host calls the hook when it first knows the values and again on a change.
`Runtime::host_preferences` holds the last report. A field is `None` when the
platform cannot tell; the host does not invent a value.

## Sources

| Field | Web | macOS |
| --- | --- | --- |
| `text_scale` | the browser's default font size (`font-size: medium`) / 16 | the body text style's point size / 13 |
| `coarse_pointer` | `(pointer: coarse)` | `false`; macOS has no touch screen |
| `direction` | `<html dir>`, else the language of `navigator.language` | the first preferred language |

Other native targets report nothing yet.

macOS has no public API that gives its accessibility text size to an app.
The body text style keeps 13 points there unless AppKit changes it, so
`text_scale` is normally 1.

## When a change is seen

- Web: the pointer kind follows its media query. Text size and direction are
  read again when the window is resized or gets focus.
- macOS: all values are read at startup and when the window gets focus.

## Decisions

- **One hook with a struct.** New preferences can be added without a new
  trait method.
- **The app follows, not the runtime.** `Application::text_scale` stays the
  only source of the layout scale, so apps that set it keep their value.
- **Direction is a default.** An app setting wins. Without one, the locale
  decides.
