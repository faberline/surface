//! Map the window theme that winit reports to the app's appearance hook.

use surface_app::{AppError, Appearance, Application, Runtime};
use winit::window::Theme;

/// Deliver a known window theme. `None` means the platform could not
/// report one; the app keeps its own default and no hook runs.
pub(crate) fn deliver<A: Application>(
    runtime: &mut Runtime<A>,
    theme: Option<Theme>,
) -> Result<bool, AppError> {
    let Some(theme) = theme else { return Ok(false) };
    runtime.appearance_changed(match theme {
        Theme::Light => Appearance::Light,
        Theme::Dark => Appearance::Dark,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use surface::{Node, Role};
    use surface_app::View;

    #[derive(Default)]
    struct App(Vec<Appearance>);

    impl Application for App {
        type Message = ();

        fn update(&mut self, _: ()) {}

        fn appearance_changed(&mut self, appearance: Appearance) -> bool {
            let changed = self.0.last() != Some(&appearance);
            self.0.push(appearance);
            changed
        }

        fn view(&self) -> View<()> {
            View::new(Node::new(Role::Window, "Appearance"))
        }
    }

    #[test]
    fn an_unknown_theme_runs_no_hook_and_a_known_theme_maps_to_the_appearance() {
        let mut runtime = Runtime::new(App::default()).unwrap();
        assert!(!deliver(&mut runtime, None).unwrap());
        assert!(runtime.app().0.is_empty());

        assert!(deliver(&mut runtime, Some(Theme::Dark)).unwrap());
        assert!(!deliver(&mut runtime, Some(Theme::Dark)).unwrap());
        assert!(deliver(&mut runtime, Some(Theme::Light)).unwrap());
        assert_eq!(
            runtime.app().0,
            [Appearance::Dark, Appearance::Dark, Appearance::Light]
        );
    }
}
