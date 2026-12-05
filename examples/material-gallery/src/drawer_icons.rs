use std::sync::OnceLock;
use surface_material::VectorIcon;

#[derive(Clone, Copy)]
pub(crate) enum DrawerIcon {
    Home,
    Archive,
    Inbox,
    Reports,
    Members,
    Settings,
    Sent,
    Trash,
}

impl DrawerIcon {
    pub(crate) fn icon(self, selected: bool) -> &'static VectorIcon {
        static ICONS: OnceLock<[[VectorIcon; 2]; 8]> = OnceLock::new();
        let icons = ICONS.get_or_init(|| {
            [
                home(),
                archive(),
                inbox(),
                reports(),
                members(),
                settings(),
                sent(),
                trash(),
            ]
        });
        &icons[self as usize][usize::from(selected)]
    }
}

fn path(contours: &[&[[f32; 2]]]) -> VectorIcon {
    VectorIcon::from_contours(contours.iter().map(|points| points.iter().copied()))
        .expect("valid Gallery drawer icon contours")
}

fn home() -> [VectorIcon; 2] {
    let roof = [
        [2., 10.],
        [12., 2.],
        [22., 10.],
        [20., 10.],
        [20., 22.],
        [4., 22.],
        [4., 10.],
    ];
    let inside = [[6., 10.], [12., 5.], [18., 10.], [18., 20.], [6., 20.]];
    let door = [[10., 22.], [10., 15.], [14., 15.], [14., 22.]];
    [path(&[&roof, &inside]), path(&[&roof, &door])]
}

fn archive() -> [VectorIcon; 2] {
    let box_face = [[3., 4.], [21., 4.], [21., 20.], [3., 20.]];
    let lid = [[5., 6.], [19., 6.], [19., 8.], [5., 8.]];
    let inside = [[5., 10.], [19., 10.], [19., 18.], [5., 18.]];
    let handle = [[9., 12.], [15., 12.], [15., 14.], [9., 14.]];
    [
        path(&[&box_face, &lid, &inside, &handle]),
        path(&[&box_face, &lid, &handle]),
    ]
}

fn inbox() -> [VectorIcon; 2] {
    let envelope = [[2., 5.], [22., 5.], [22., 19.], [2., 19.]];
    let flap = [[5., 7.], [19., 7.], [12., 12.]];
    let pocket = [[4., 9.], [12., 14.], [20., 9.], [20., 17.], [4., 17.]];
    let seam = [
        [3., 6.],
        [12., 12.],
        [21., 6.],
        [21., 8.],
        [12., 14.],
        [3., 8.],
    ];
    [
        path(&[&envelope, &flap, &pocket]),
        path(&[&envelope, &seam]),
    ]
}

fn reports() -> [VectorIcon; 2] {
    let sheet = [[5., 2.], [14., 2.], [20., 8.], [20., 22.], [5., 22.]];
    let inside = [
        [7., 4.],
        [13., 4.],
        [13., 9.],
        [18., 9.],
        [18., 20.],
        [7., 20.],
    ];
    let fold = [[15., 4.5], [18., 7.5], [15., 7.5]];
    let line_one = [[9., 12.], [16., 12.], [16., 14.], [9., 14.]];
    let line_two = [[9., 16.], [16., 16.], [16., 18.], [9., 18.]];
    [
        path(&[&sheet, &inside, &fold, &line_one, &line_two]),
        path(&[&sheet, &fold, &line_one, &line_two]),
    ]
}

fn members() -> [VectorIcon; 2] {
    let head = [
        [7., 3.],
        [11., 3.],
        [13., 5.],
        [13., 9.],
        [11., 11.],
        [7., 11.],
        [5., 9.],
        [5., 5.],
    ];
    let face = [
        [7., 6.],
        [8., 5.],
        [10., 5.],
        [11., 6.],
        [11., 8.],
        [10., 9.],
        [8., 9.],
        [7., 8.],
    ];
    let shoulders = [
        [1., 21.],
        [1., 17.],
        [4., 14.],
        [14., 14.],
        [17., 17.],
        [17., 21.],
    ];
    let chest = [
        [3., 19.],
        [3., 18.],
        [5., 16.],
        [13., 16.],
        [15., 18.],
        [15., 19.],
    ];
    let second_head = [
        [15., 3.],
        [18., 4.],
        [20., 6.],
        [20., 8.],
        [18., 10.],
        [15., 11.],
        [16., 8.],
        [16., 6.],
    ];
    let second_shoulders = [
        [17., 14.],
        [20., 14.],
        [23., 17.],
        [23., 21.],
        [19., 21.],
        [19., 18.],
    ];
    [
        path(&[
            &head,
            &face,
            &shoulders,
            &chest,
            &second_head,
            &second_shoulders,
        ]),
        path(&[&head, &shoulders, &second_head, &second_shoulders]),
    ]
}

fn settings() -> [VectorIcon; 2] {
    let gear = [
        [10., 2.],
        [14., 2.],
        [15., 5.],
        [17., 6.],
        [20., 5.],
        [22., 9.],
        [20., 11.],
        [20., 13.],
        [22., 15.],
        [20., 19.],
        [17., 18.],
        [15., 19.],
        [14., 22.],
        [10., 22.],
        [9., 19.],
        [7., 18.],
        [4., 19.],
        [2., 15.],
        [4., 13.],
        [4., 11.],
        [2., 9.],
        [4., 5.],
        [7., 6.],
        [9., 5.],
    ];
    let inside = gear.map(|point| point.map(|axis| 12. + (axis - 12.) * 0.75));
    let ring = [
        [10., 7.],
        [14., 7.],
        [17., 10.],
        [17., 14.],
        [14., 17.],
        [10., 17.],
        [7., 14.],
        [7., 10.],
    ];
    let hub = [
        [11., 9.],
        [13., 9.],
        [15., 11.],
        [15., 13.],
        [13., 15.],
        [11., 15.],
        [9., 13.],
        [9., 11.],
    ];
    [path(&[&gear, &inside, &ring, &hub]), path(&[&gear, &hub])]
}

fn sent() -> [VectorIcon; 2] {
    let plane = [
        [2., 4.],
        [22., 12.],
        [2., 20.],
        [4., 13.],
        [13., 12.],
        [4., 11.],
    ];
    let top = [[5., 7.], [16., 11.], [6., 9.]];
    let bottom = [[5., 17.], [6., 15.], [16., 13.]];
    [path(&[&plane, &top, &bottom]), path(&[&plane])]
}

fn trash() -> [VectorIcon; 2] {
    let lid = [
        [3., 5.],
        [9., 5.],
        [9., 3.],
        [15., 3.],
        [15., 5.],
        [21., 5.],
        [21., 7.],
        [3., 7.],
    ];
    let body = [[5., 8.], [19., 8.], [18., 21.], [6., 21.]];
    let inside = [[7., 10.], [17., 10.], [16., 19.], [8., 19.]];
    let left = [[9., 11.], [11., 11.], [11., 18.], [9., 18.]];
    let right = [[13., 11.], [15., 11.], [15., 18.], [13., 18.]];
    [
        path(&[&lid, &body, &inside, &left, &right]),
        path(&[&lid, &body, &left, &right]),
    ]
}
