use std::sync::OnceLock;
use surface_material::VectorIcon;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Destination {
    #[default]
    Home,
    Inbox,
    Archive,
}

impl Destination {
    pub(crate) fn rail_icon(self, selected: bool) -> &'static VectorIcon {
        use crate::drawer_icons::DrawerIcon;
        match self {
            Self::Home => DrawerIcon::Home,
            Self::Inbox => DrawerIcon::Inbox,
            Self::Archive => DrawerIcon::Archive,
        }
        .icon(selected)
    }

    pub(crate) fn icon(self) -> &'static VectorIcon {
        static HOME: OnceLock<VectorIcon> = OnceLock::new();
        static INBOX: OnceLock<VectorIcon> = OnceLock::new();
        static ARCHIVE: OnceLock<VectorIcon> = OnceLock::new();
        match self {
            Self::Home => HOME.get_or_init(|| {
                VectorIcon::new([
                    [2., 11.],
                    [12., 2.],
                    [22., 11.],
                    [20., 11.],
                    [20., 21.],
                    [14., 21.],
                    [14., 15.],
                    [10., 15.],
                    [10., 21.],
                    [4., 21.],
                    [4., 11.],
                ])
                .expect("valid home contour")
            }),
            Self::Inbox => INBOX.get_or_init(|| {
                let outer = [[2., 5.], [22., 5.], [22., 19.], [2., 19.]];
                let flap = [[5., 7.], [19., 7.], [12., 12.]];
                let pocket = [[4., 9.], [12., 14.], [20., 9.], [20., 17.], [4., 17.]];
                VectorIcon::from_contours(
                    [outer.as_slice(), flap.as_slice(), pocket.as_slice()]
                        .map(|path| path.iter().copied()),
                )
                .expect("valid inbox contours")
            }),
            Self::Archive => ARCHIVE.get_or_init(|| {
                VectorIcon::from_contours([
                    [[2., 4.], [22., 4.], [22., 8.], [2., 8.]],
                    [[4., 9.], [20., 9.], [20., 21.], [4., 21.]],
                    [[9., 12.], [15., 12.], [15., 14.], [9., 14.]],
                ])
                .expect("valid archive contours")
            }),
        }
    }
}

pub(crate) fn search() -> &'static VectorIcon {
    search_rail_icon(false)
}

pub(crate) fn search_rail_icon(selected: bool) -> &'static VectorIcon {
    static SEARCH: OnceLock<[VectorIcon; 2]> = OnceLock::new();
    &SEARCH.get_or_init(|| {
        let ring = [
            [3., 6.],
            [6., 3.],
            [12., 3.],
            [15., 6.],
            [15., 12.],
            [12., 15.],
            [6., 15.],
            [3., 12.],
        ];
        let hole = [
            [5., 7.],
            [7., 5.],
            [11., 5.],
            [13., 7.],
            [13., 11.],
            [11., 13.],
            [7., 13.],
            [5., 11.],
        ];
        let handle = [[14., 16.], [16., 14.], [22., 20.], [20., 22.]];
        let make = |hole: [[f32; 2]; 8]| {
            VectorIcon::from_contours(
                [ring.as_slice(), hole.as_slice(), handle.as_slice()]
                    .map(|path| path.iter().copied()),
            )
            .expect("valid search contours")
        };
        let smaller_hole = hole.map(|point| point.map(|axis| 9. + (axis - 9.) * 0.72));
        [make(hole), make(smaller_hole)]
    })[usize::from(selected)]
}

pub(crate) fn more() -> &'static VectorIcon {
    more_rail_icon(false)
}

pub(crate) fn more_rail_icon(selected: bool) -> &'static VectorIcon {
    static MORE: OnceLock<[VectorIcon; 2]> = OnceLock::new();
    &MORE.get_or_init(|| {
        let dots = [5., 12., 19.].map(|center| {
            [
                [center - 1., 10.],
                [center + 1., 10.],
                [center + 2., 11.],
                [center + 2., 13.],
                [center + 1., 14.],
                [center - 1., 14.],
                [center - 2., 13.],
                [center - 2., 11.],
            ]
        });
        let heavier = dots.map(|dot| {
            let center = (dot[0][0] + dot[1][0]) * 0.5;
            dot.map(|[x, y]| [center + (x - center) * 1.3, 12. + (y - 12.) * 1.3])
        });
        [dots, heavier]
            .map(|points| VectorIcon::from_contours(points).expect("valid more icon contours"))
    })[usize::from(selected)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_rail_icons_have_distinct_artwork() {
        for destination in [Destination::Home, Destination::Inbox, Destination::Archive] {
            assert_ne!(destination.rail_icon(false), destination.rail_icon(true));
        }
        assert_ne!(search_rail_icon(false), search_rail_icon(true));
        assert_ne!(more_rail_icon(false), more_rail_icon(true));
    }
}
