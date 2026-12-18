//! Public contact behavior, independent of the host frame rate.
use surface_app::{
    NestedTouchBounds as Bounds, NestedTouchMotion as Motion, NestedTouchOrder as Order,
    NestedTouchPosition as Position, NestedTouchResult as Contact,
};

const START: Bounds = Bounds {
    scroll: 25.,
    scroll_max: 120.,
    sheet: 60.,
    sheet_min: 10.,
    sheet_max: 80.,
};
const ORDERS: [Order; 2] = [Order::ContentFirstOnReveal, Order::SheetFirst];

#[test]
fn the_initial_contact_must_fit_both_ranges_even_with_zero_travel() {
    for bounds in [
        Bounds {
            scroll_max: -1.,
            ..START
        },
        Bounds {
            scroll: -1.,
            ..START
        },
        Bounds {
            scroll: 121.,
            ..START
        },
        Bounds {
            sheet_min: 81.,
            ..START
        },
        Bounds { sheet: 9., ..START },
        Bounds {
            sheet: 81.,
            ..START
        },
        Bounds {
            scroll_max: f32::NAN,
            ..START
        },
        Bounds {
            sheet_min: f32::NEG_INFINITY,
            ..START
        },
    ] {
        assert!(Motion::new(bounds, None).is_none(), "{bounds:?}");
    }
    let stationary = Bounds {
        scroll: 0.,
        scroll_max: 0.,
        sheet_min: 60.,
        sheet_max: 60.,
        ..START
    };
    for order in ORDERS {
        let mut motion = Motion::new_with_order(stationary, None, order).unwrap();
        assert_eq!(
            motion.update(0., -50., None, true),
            Contact::End(Position {
                scroll: 0.,
                sheet: 60.,
                velocity_y: 0.
            })
        );
    }
}

#[test]
fn nonfinite_input_rolls_back_both_previews_and_retires_the_contact() {
    for order in ORDERS {
        for (dx, dy) in [(f32::NAN, 5.), (2., f32::NEG_INFINITY)] {
            let mut motion = Motion::new_with_order(START, Some(0.), order).unwrap();
            assert_eq!(
                motion.update(0., -50., Some(25.), false),
                Contact::Preview(Position {
                    scroll: 55.,
                    sheet: 80.,
                    velocity_y: -1000.
                })
            );
            assert_eq!(
                motion.update(dx, dy, Some(35.), false),
                Contact::Cancel(Position {
                    scroll: 25.,
                    sheet: 60.,
                    velocity_y: 0.
                })
            );
            assert_eq!(motion.update(0., 40., Some(45.), true), Contact::Retired);
            assert_eq!(motion.cancel(), Contact::Retired);
        }
    }
}

#[test]
fn only_fresh_movement_contributes_to_release_velocity() {
    for (ms, dy, expected) in [
        (9., -30., -1000.),
        (10., -30., -1000.),
        (10.5, -30., -1000.),
        (11., -30., -5500.),
        (110., -30., -550.),
        (110., -20., -1000.),
        (110.5, -20., 0.),
        (111., -30., 0.),
    ] {
        let mut motion = Motion::new(START, Some(0.)).unwrap();
        assert_eq!(motion.update(1., 1., Some(1.), false), Contact::Pending);
        assert_eq!(
            motion.update(0., -20., Some(10.), false),
            Contact::Preview(Position {
                scroll: 25.,
                sheet: 80.,
                velocity_y: -1000.
            })
        );
        let Contact::End(end) = motion.update(0., dy, Some(ms), true) else {
            panic!("expected a release")
        };
        assert_eq!(end.velocity_y, expected, "release at {ms} with y={dy}");
        assert_eq!((end.scroll, end.sheet), (5. - dy, 80.));
        assert_eq!(motion.cancel(), Contact::Retired);
    }
}

#[test]
fn an_unrepresentable_velocity_still_stops_at_the_sheet_and_content_limits() {
    for order in ORDERS {
        let mut motion = Motion::new_with_order(START, Some(0.), order).unwrap();
        assert_eq!(
            motion.update(0., -f32::MAX, Some(1.), true),
            Contact::End(Position {
                scroll: 120.,
                sheet: 80.,
                velocity_y: 0.
            })
        );
    }
}
