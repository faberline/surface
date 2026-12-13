use surface::{Color, Length, Node, Role, Style};
use surface_app::View;

use crate::{Theme, VectorIcon};

/// The display size of a standalone icon. Every size scales the 24 px path
/// data. 20, 24, 40 and 48 dp are Material Symbols optical sizes. 16 dp is
/// not one: it is the 24 px drawing, scaled down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconSize {
    /// 16 dp, for icons next to text in dense desktop rows. The icon size
    /// does not change the touch target of a button.
    Dp16,
    /// 20 dp, for dense layouts.
    Dp20,
    /// 24 dp, the Material default.
    #[default]
    Dp24,
    Dp40,
    Dp48,
}

impl IconSize {
    /// The width and height in logical pixels.
    pub fn dp(self) -> f32 {
        match self {
            Self::Dp16 => 16.,
            Self::Dp20 => 20.,
            Self::Dp24 => 24.,
            Self::Dp40 => 40.,
            Self::Dp48 => 48.,
        }
    }
}

impl Theme {
    /// Draw a standalone icon in the On Surface Variant color.
    ///
    /// The icon does not take focus or input and does not appear in the
    /// accessibility tree. Put its meaning in nearby text. For an action,
    /// use an icon button, which carries a name.
    pub fn decorative_icon<M>(&self, id: &str, icon: &VectorIcon, size: IconSize) -> View<M> {
        self.decorative_icon_with_color(id, icon, size, self.colors.on_surface_variant)
    }

    /// Draw a decorative standalone icon in the given color.
    /// See [`Theme::decorative_icon`].
    pub fn decorative_icon_with_color<M>(
        &self,
        id: &str,
        icon: &VectorIcon,
        size: IconSize,
        color: Color,
    ) -> View<M> {
        let length = Length::Px(size.dp());
        let contour = icon
            .contour_dp(size.dp(), color)
            .expect("an icon is valid at every icon size");
        View::new(
            Node::new(Role::Group, "")
                .id(id)
                .styled(Style::row().width(length).height(length).clip(true))
                .fill_contour(contour),
        )
    }
}
