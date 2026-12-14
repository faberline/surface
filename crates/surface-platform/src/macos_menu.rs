use crate::{HostError, NativeMenu};
use objc2::rc::Retained;
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSApplication, NSMenu, NSMenuItem};
use objc2_foundation::{ns_string, NSObject, NSString};

define_class!(
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[name = "FaberlineSurfaceMenuTarget"]
    #[ivars = Box<dyn Fn(isize)>]
    struct MenuTarget;

    impl MenuTarget {
        #[unsafe(method(surfaceMenuAction:))]
        fn perform(&self, item: &NSMenuItem) {
            (self.ivars())(item.tag());
        }
    }
);

pub(crate) enum MenuAction {
    Quit,
    Item(usize),
}

/// Extract custom menus and whether the caller explicitly requested menus.
/// Even when no custom menus were supplied, the host still installs the Quit
/// item hook so Cmd+Q and App menu Quit route through `close_requested`.
pub(crate) fn take_install_plan<M>(
    native_menus: &mut Option<Vec<NativeMenu<M>>>,
) -> (Vec<NativeMenu<M>>, bool) {
    match native_menus.take() {
        Some(menus) => (menus, true),
        None => (Vec::new(), false),
    }
}

pub(crate) struct Menu<M> {
    menubar: Retained<NSMenu>,
    quit: Retained<NSMenuItem>,
    additions: Vec<Retained<NSMenuItem>>,
    _target: Retained<MenuTarget>,
    messages: Vec<M>,
}

impl<M: Clone> Menu<M> {
    pub(crate) fn install(
        menus: Vec<NativeMenu<M>>,
        on_action: impl Fn(MenuAction) + 'static,
    ) -> Result<Self, HostError> {
        let mtm = MainThreadMarker::new()
            .ok_or_else(|| HostError::new("native menus must be installed on the main thread"))?;
        let app = NSApplication::sharedApplication(mtm);
        let menubar = app
            .mainMenu()
            .ok_or_else(|| HostError::new("missing macOS menu bar"))?;
        let quit = menubar
            .itemArray()
            .iter()
            .filter_map(|item| item.submenu())
            .flat_map(|menu| menu.itemArray().to_vec())
            .find(|item| item.action() == Some(sel!(terminate:)))
            .ok_or_else(|| HostError::new("missing macOS Quit menu item"))?;
        let target = MenuTarget::alloc(mtm).set_ivars(Box::new(move |index| {
            let action = usize::try_from(index).map_or(MenuAction::Quit, MenuAction::Item);
            on_action(action);
        }));
        // SAFETY: Initialize the declared NSObject subclass after setting ivars.
        let target: Retained<MenuTarget> = unsafe { msg_send![super(target), init] };
        quit.setTag(-1);
        // SAFETY: The target implements this action and lives until Drop restores Quit.
        unsafe {
            quit.setAction(Some(sel!(surfaceMenuAction:)));
            quit.setTarget(Some(&target));
        }

        let mut additions = Vec::new();
        let mut messages = Vec::new();
        for menu in menus {
            let title = NSString::from_str(&menu.title);
            let parent = NSMenuItem::new(mtm);
            parent.setTitle(&title);
            let submenu = NSMenu::initWithTitle(mtm.alloc(), &title);
            for item in menu.items {
                let title = NSString::from_str(&item.title);
                // SAFETY: The action matches the retained target's method.
                let native = unsafe {
                    NSMenuItem::initWithTitle_action_keyEquivalent(
                        mtm.alloc(),
                        &title,
                        Some(sel!(surfaceMenuAction:)),
                        ns_string!(""),
                    )
                };
                native.setTag(messages.len() as isize);
                // SAFETY: The target is retained until the menu is removed.
                unsafe { native.setTarget(Some(&target)) };
                submenu.addItem(&native);
                messages.push(item.message);
            }
            parent.setSubmenu(Some(&submenu));
            menubar.addItem(&parent);
            additions.push(parent);
        }
        Ok(Self {
            menubar,
            quit,
            additions,
            _target: target,
            messages,
        })
    }

    pub(crate) fn message(&self, index: usize) -> Option<M> {
        self.messages.get(index).cloned()
    }
}

impl<M> Drop for Menu<M> {
    fn drop(&mut self) {
        for item in &self.additions {
            self.menubar.removeItem(item);
        }
        self.quit.setTag(0);
        // SAFETY: Restore the default first-responder target and AppKit action.
        unsafe {
            self.quit.setTarget(None);
            self.quit.setAction(Some(sel!(terminate:)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NativeMenuItem;

    #[test]
    fn default_config_still_installs_quit_interception() {
        let mut none: Option<Vec<NativeMenu<()>>> = None;
        let (menus, explicit) = take_install_plan(&mut none);
        assert!(menus.is_empty());
        assert!(!explicit);

        let mut custom = Some(vec![NativeMenu {
            title: "File".to_owned(),
            items: vec![NativeMenuItem {
                title: "Open".to_owned(),
                message: (),
            }],
        }]);
        let (menus, explicit) = take_install_plan(&mut custom);
        assert_eq!(menus.len(), 1);
        assert!(explicit);
        assert!(custom.is_none());
    }
}
