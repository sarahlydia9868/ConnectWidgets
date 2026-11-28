use crate::feedback::BadgeSeverity;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ColumnAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ColumnPin {
    #[default]
    None,
    Left,
    Right,
}

#[derive(Clone, PartialEq, Debug)]
pub struct TableColumn {
    pub key: String,
    pub header: String,
    pub sortable: bool,
    pub align: ColumnAlign,
    pub width_px: Option<f64>,
    pub min_width_px: f64,
    pub pin: ColumnPin,
}

impl TableColumn {
    pub fn new(key: impl Into<String>, header: impl Into<String>, sortable: bool) -> Self {
        Self {
            key: key.into(),
            header: header.into(),
            sortable,
            align: ColumnAlign::Left,
            width_px: None,
            min_width_px: 84.0,
            pin: ColumnPin::None,
        }
    }

    pub fn with_align(mut self, align: ColumnAlign) -> Self {
        self.align = align;
        self
    }

    pub fn with_width(mut self, width_px: f64) -> Self {
        self.width_px = Some(width_px.max(48.0));
        self
    }

    pub fn with_min_width(mut self, min_width_px: f64) -> Self {
        self.min_width_px = min_width_px.max(48.0);
        self
    }

    pub fn pinned_left(mut self) -> Self {
        self.pin = ColumnPin::Left;
        self
    }

    pub fn pinned_right(mut self) -> Self {
        self.pin = ColumnPin::Right;
        self
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TableCell {
    pub text: String,
    pub sort_key: String,
    pub mono: bool,
    pub bold: bool,
    pub badge: Option<BadgeSeverity>,
}

impl TableCell {
    pub fn plain(text: impl Into<String>) -> Self {
        let t = text.into();
        Self {
            sort_key: t.clone(),
            text: t,
            mono: false,
            bold: false,
            badge: None,
        }
    }

    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }

    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    pub fn badge(text: impl Into<String>, severity: BadgeSeverity) -> Self {
        let t = text.into();
        Self {
            sort_key: t.clone(),
            text: t,
            mono: false,
            bold: false,
            badge: Some(severity),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TableRow {
    pub id: String,
    pub cells: Vec<TableCell>,
}

pub fn clamp_column_width(orig_width: f64, delta_x: f64, min_width: f64) -> f64 {
    (orig_width + delta_x).clamp(min_width.max(48.0), 1200.0)
}

/// Computes `(start_idx, end_idx, total_pages)` for 1-based `page` and `page_size`.
pub fn paginate_slice_bounds(total: usize, page: usize, page_size: usize) -> (usize, usize, usize) {
    let ps = page_size.max(1);
    let total_pages = total.div_ceil(ps).max(1);
    let clamped_page = page.clamp(1, total_pages);
    let start = (clamped_page - 1) * ps;
    let end = (start + ps).min(total);
    (start.min(total), end, total_pages)
}
