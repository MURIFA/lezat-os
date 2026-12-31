/// A 2D character buffer for rendering ASCII interfaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Canvas {
    width: usize,
    height: usize,
    cells: Vec<char>,
}

impl Canvas {
    /// Creates a new canvas filled with blank spaces.
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![' '; width * height],
        }
    }

    /// Resets every cell on the canvas back to a space.
    pub fn clear(&mut self) {
        self.cells.fill(' ');
    }

    /// Sets a single character at `(x, y)`. Out-of-bounds writes are safely ignored.
    pub fn set_char(&mut self, x: usize, y: usize, ch: char) {
        if x < self.width && y < self.height {
            self.cells[y * self.width + x] = ch;
        }
    }

    /// Returns the character at `(x, y)`, or `None` if out of bounds.
    pub fn get_char(&self, x: usize, y: usize) -> Option<char> {
        if x < self.width && y < self.height {
            Some(self.cells[y * self.width + x])
        } else {
            None
        }
    }

    /// Draws a single-line string starting at `(x, y)`, clipping at the right edge.
    pub fn draw_text(&mut self, x: usize, y: usize, text: &str) {
        for (i, ch) in text.chars().enumerate() {
            self.set_char(x + i, y, ch);
        }
    }

    /// Draws an ASCII frame with an optional title on the top border.
    pub fn draw_box(&mut self, x: usize, y: usize, width: usize, height: usize, title: &str) {
        if width < 2 || height < 2 {
            return;
        }

        let right = x + width - 1;
        let bottom = y + height - 1;

        self.set_char(x, y, '+');
        self.set_char(right, y, '+');
        self.set_char(x, bottom, '+');
        self.set_char(right, bottom, '+');

        for col in (x + 1)..right {
            self.set_char(col, y, '-');
            self.set_char(col, bottom, '-');
        }

        for row in (y + 1)..bottom {
            self.set_char(x, row, '|');
            self.set_char(right, row, '|');
        }

        if !title.is_empty() && width > 4 {
            for (i, ch) in title.chars().take(width - 4).enumerate() {
                self.set_char(x + 2 + i, y, ch);
            }
        }
    }

    /// Draws a horizontal ASCII progress bar (`[#####-----]`) for a 0.0 - 100.0 percentage.
    pub fn draw_bar(&mut self, x: usize, y: usize, width: usize, percent: f64) {
        if width < 3 {
            return;
        }

        let inner_width = width - 2;
        let clamped = percent.clamp(0.0, 100.0);
        let filled = ((clamped / 100.0) * inner_width as f64).round() as usize;

        self.set_char(x, y, '[');
        for i in 0..inner_width {
            let ch = if i < filled { '#' } else { '-' };
            self.set_char(x + 1 + i, y, ch);
        }
        self.set_char(x + width - 1, y, ']');
    }

    /// Converts the 2D buffer into a multi-line string ready for terminal output.
    pub fn render(&self) -> String {
        let mut output = String::with_capacity((self.width + 1) * self.height);

        for row in 0..self.height {
            let start = row * self.width;
            let end = start + self.width;

            for ch in &self.cells[start..end] {
                output.push(*ch);
            }

            if row + 1 < self.height {
                output.push('\n');
            }
        }

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_text_and_clips_out_of_bounds() {
        let mut canvas = Canvas::new(5, 1);
        canvas.draw_text(2, 0, "LEZAT");
        assert_eq!(canvas.render(), "  LEZ");
    }

    #[test]
    fn draws_box_with_title() {
        let mut canvas = Canvas::new(10, 3);
        canvas.draw_box(0, 0, 10, 3, " OS ");
        let expected = "\
+- OS ---+
|        |
+--------+";
        assert_eq!(canvas.render(), expected);
    }

    #[test]
    fn draws_progress_bar() {
        let mut canvas = Canvas::new(12, 1);
        canvas.draw_bar(0, 0, 12, 50.0);
        assert_eq!(canvas.render(), "[#####-----]");
    }
}