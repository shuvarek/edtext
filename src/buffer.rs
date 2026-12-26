use std::cell::OnceCell;
use std::ops::Range;

use eframe::egui::text::CharIndex;

#[derive(Debug, Default)]
pub struct GapBuffer {
    before: String,
    after: String,
    cache: OnceCell<String>,
}

impl GapBuffer {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            before: text.into(),
            after: String::new(),
            cache: OnceCell::new(),
        }
    }

    pub fn as_str(&self) -> &str {
        self.cache.get_or_init(|| {
            let mut text = String::with_capacity(self.before.len() + self.after.len());
            text.push_str(&self.before);
            text.push_str(&self.after);
            text
        })
    }

    pub fn text(&self) -> String {
        self.as_str().to_owned()
    }

    pub fn char_len(&self) -> usize {
        self.as_str().chars().count()
    }

    pub fn gap_char(&self) -> usize {
        self.before.chars().count()
    }

    pub fn set_gap_char(&mut self, char_index: usize) {
        let byte_index = {
            let text = self.as_str();
            byte_index_from_char(text, char_index)
        };
        self.move_gap_to_byte(byte_index);
    }

    pub fn insert_at_char(&mut self, text: &str, char_index: usize) -> usize {
        if char_index > self.char_len() {
            return 0;
        }

        let byte_index = {
            let current = self.as_str();
            byte_index_from_char(current, char_index)
        };
        self.move_gap_to_byte(byte_index);
        self.before.push_str(text);
        self.cache = OnceCell::new();
        text.chars().count()
    }

    pub fn delete_chars(&mut self, start: usize, end: usize) {
        if start >= end {
            return;
        }

        let len = self.char_len();
        if start >= len {
            return;
        }
        let end = end.min(len);
        let (start_byte, end_byte) = {
            let text = self.as_str();
            (
                byte_index_from_char(text, start),
                byte_index_from_char(text, end),
            )
        };

        self.move_gap_to_byte(start_byte);
        self.after.drain(..end_byte - start_byte);
        self.cache = OnceCell::new();
    }

    fn move_gap_to_byte(&mut self, new_position: usize) {
        let old_position = self.before.len();
        if new_position == old_position {
            return;
        }

        assert!(new_position <= old_position + self.after.len());
        assert!(self.as_str().is_char_boundary(new_position));

        if new_position < old_position {
            let moved = self.before.split_off(new_position);
            self.after.insert_str(0, &moved);
        } else {
            let moved: String = self.after.drain(..new_position - old_position).collect();
            self.before.push_str(&moved);
        }
    }
}

fn byte_index_from_char(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map_or(text.len(), |(byte_index, _)| byte_index)
}

impl eframe::egui::TextBuffer for GapBuffer {
    fn is_mutable(&self) -> bool {
        true
    }

    fn as_str(&self) -> &str {
        GapBuffer::as_str(self)
    }

    fn insert_text(&mut self, text: &str, char_index: CharIndex) -> usize {
        self.insert_at_char(text, char_index.0)
    }

    fn delete_char_range(&mut self, char_range: Range<CharIndex>) {
        self.delete_chars(char_range.start.0, char_range.end.0);
    }

    fn type_id(&self) -> core::any::TypeId {
        core::any::TypeId::of::<Self>()
    }
}

#[cfg(test)]
mod tests {
    use super::GapBuffer;
    use eframe::egui::text::CharIndex;

    #[test]
    fn inserts_text_at_character_position() {
        let mut buffer = GapBuffer::new("ac");

        assert_eq!(buffer.insert_at_char("b", 1), 1);
        assert_eq!(buffer.as_str(), "abc");
        assert_eq!(buffer.gap_char(), 2);
    }

    #[test]
    fn deletes_character_range() {
        let mut buffer = GapBuffer::new("abcd");

        buffer.delete_chars(1, 3);

        assert_eq!(buffer.as_str(), "ad");
        assert_eq!(buffer.gap_char(), 1);
    }

    #[test]
    fn moving_gap_preserves_text() {
        let mut buffer = GapBuffer::new("abcdef");

        buffer.set_gap_char(2);
        assert_eq!(buffer.gap_char(), 2);
        buffer.set_gap_char(5);

        assert_eq!(buffer.as_str(), "abcdef");
        assert_eq!(buffer.gap_char(), 5);
    }

    #[test]
    fn supports_unicode_character_indices() {
        let mut buffer = GapBuffer::new("AżB");

        buffer.set_gap_char(2);
        buffer.insert_at_char("X", 2);
        assert_eq!(buffer.as_str(), "AżXB");

        buffer.delete_chars(1, 3);
        assert_eq!(buffer.as_str(), "AB");
    }

    #[test]
    fn egui_text_buffer_edits_gap_buffer() {
        let mut buffer = GapBuffer::new("ac");

        let inserted = eframe::egui::TextBuffer::insert_text(&mut buffer, "b", CharIndex(1));
        assert_eq!(inserted, 1);
        assert_eq!(buffer.as_str(), "abc");

        eframe::egui::TextBuffer::delete_char_range(&mut buffer, CharIndex(1)..CharIndex(2));
        assert_eq!(buffer.as_str(), "ac");
    }
}
