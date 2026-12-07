//! A row of small widgets (tags) that wraps onto more lines when it runs out
//! of width. Unlike `gtk::FlowBox`, it measures its height for the width it
//! is then given, so its lines never spill over what comes below, and it
//! asks for no more than its widest child: a long row of tags never widens
//! the window.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

const SPACING: i32 = 4;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct WrapBox;

    #[glib::object_subclass]
    impl ObjectSubclass for WrapBox {
        const NAME: &'static str = "BsWrapBox";
        type Type = super::WrapBox;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("wrapbox");
        }
    }

    impl ObjectImpl for WrapBox {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for WrapBox {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let children = self.obj().laid_out_children();
            if orientation == gtk::Orientation::Horizontal {
                // At least the widest child; at best all of them on one line.
                let mut min = 0;
                let mut nat = 0;
                for (i, child) in children.iter().enumerate() {
                    let (cmin, cnat, _, _) = child.measure(orientation, -1);
                    min = min.max(cmin);
                    nat += cnat + if i > 0 { SPACING } else { 0 };
                }
                (min, nat, -1, -1)
            } else {
                let width = if for_size < 0 { i32::MAX } else { for_size };
                let height = lines(&children, width).last().map_or(0, |l| l.y + l.height);
                (height, height, -1, -1)
            }
        }

        fn size_allocate(&self, width: i32, _height: i32, _baseline: i32) {
            let widget = self.obj();
            let rtl = widget.direction() == gtk::TextDirection::Rtl;
            let children = widget.laid_out_children();
            for line in lines(&children, width) {
                for p in line.items {
                    let x = if rtl { width - p.x - p.width } else { p.x };
                    let y = line.y + (line.height - p.height) / 2;
                    p.child.size_allocate(&gtk::Allocation::new(x, y, p.width, p.height), -1);
                }
            }
        }
    }
}

glib::wrapper! {
    pub struct WrapBox(ObjectSubclass<imp::WrapBox>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for WrapBox {
    fn default() -> Self {
        Self::new()
    }
}

impl WrapBox {
    pub fn new() -> Self {
        glib::Object::new()
    }

    pub fn append(&self, child: &impl IsA<gtk::Widget>) {
        child.set_parent(self);
    }

    fn laid_out_children(&self) -> Vec<gtk::Widget> {
        let mut out = Vec::new();
        let mut next = self.first_child();
        while let Some(child) = next {
            next = child.next_sibling();
            if child.should_layout() {
                out.push(child);
            }
        }
        out
    }
}

struct Placed<'a> {
    child: &'a gtk::Widget,
    x: i32,
    width: i32,
    height: i32,
}

struct Line<'a> {
    y: i32,
    height: i32,
    items: Vec<Placed<'a>>,
}

/// Children at their natural width (no wider than a line), left to right,
/// starting a new line when the next one does not fit.
fn lines(children: &[gtk::Widget], width: i32) -> Vec<Line<'_>> {
    let mut out: Vec<Line> = Vec::new();
    let mut x = 0;
    for child in children {
        let (cmin, cnat, _, _) = child.measure(gtk::Orientation::Horizontal, -1);
        let w = cnat.min(width).max(cmin);
        let (_, h, _, _) = child.measure(gtk::Orientation::Vertical, w);
        let fits = out.last().is_some_and(|l| !l.items.is_empty() && x + SPACING + w <= width);
        if fits {
            x += SPACING;
        } else {
            let y = out.last().map_or(0, |l| l.y + l.height + SPACING);
            out.push(Line { y, height: 0, items: Vec::new() });
            x = 0;
        }
        let line = out.last_mut().expect("a line was just pushed");
        line.items.push(Placed { child, x, width: w, height: h });
        line.height = line.height.max(h);
        x += w;
    }
    out
}
