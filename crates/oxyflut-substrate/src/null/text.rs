use std::marker::PhantomData;
use std::rc::Rc;

use crate::contract::{
    Point, Rect, ResourceGeneration, SubstrateText, TextAffinity, TextHit, TextIndex,
    TextIndexUnit, TextRange, TextStyleRun,
};
use crate::null::error::NullError;
use crate::null::scene::validate_color;

/// An immutable deterministic test paragraph.
///
/// This is not a production-shaped paragraph. It uses one Unicode scalar value as a test grapheme boundary, monospace-style scalar advances, simple width wrapping, and left-to-right geometry. It does not implement extended grapheme segmentation, bidirectional reordering, font parsing, shaping, or platform line breaking.
#[derive(Clone, Debug)]
pub struct NullParagraph {
    text: String,
    style_runs: Vec<TextStyleRun>,
    maximum_width: f32,
    line_height: f32,
    width: f32,
    height: f32,
    scalar_count: u32,
    scalars: Vec<ScalarLayout>,
    lines: Vec<LineLayout>,
    boundaries: Vec<TextBoundary>,
}

impl NullParagraph {
    /// Returns the immutable UTF-8 source text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Returns the validated contiguous style runs used by the test layout.
    pub fn style_runs(&self) -> &[TextStyleRun] {
        &self.style_runs
    }

    /// Returns the layout maximum width in logical pixels.
    pub fn maximum_width(&self) -> f32 {
        self.maximum_width
    }

    /// Returns the widest test-layout line width in logical pixels.
    pub fn width(&self) -> f32 {
        self.width
    }

    /// Returns the test-layout height in logical pixels.
    pub fn height(&self) -> f32 {
        self.height
    }

    /// Returns the number of deterministic test lines.
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// Returns the number of Unicode scalar values in the paragraph.
    pub fn scalar_count(&self) -> u32 {
        self.scalar_count
    }
}

#[derive(Clone, Copy, Debug)]
struct ScalarLayout {
    line: usize,
    x: f32,
    advance: f32,
}

#[derive(Clone, Copy, Debug)]
struct LineLayout {
    start_scalar: usize,
    end_scalar: usize,
    width: f32,
}

#[derive(Clone, Copy, Debug)]
struct TextBoundary {
    utf8: u32,
    utf16: u32,
}

/// Deterministic pure-standard-library test text implementation.
///
/// Nonempty text requires ordered, nonoverlapping style runs that contiguously cover the source. Unicode scalar-value positions are reported for both `Grapheme` and `Logical` indices; this honest simplification is test-only and is not extended grapheme or production bidirectional semantics. Caret affinity selects the upstream line end or downstream line start only at deterministic line boundaries and does not model bidirectional affinity. Hit tests return `Logical` indices, and selection queries write the available prefix while returning the total rectangle count. The mutable implementation is structurally confined to its owner execution domain.
#[derive(Debug)]
pub struct NullText {
    fonts: Vec<Vec<u8>>,
    next_font_generation: u64,
    domain_marker: PhantomData<Rc<()>>,
}

impl NullText {
    pub(crate) fn new() -> Self {
        Self {
            fonts: Vec::new(),
            next_font_generation: 1,
            domain_marker: PhantomData,
        }
    }

    /// Returns bytes registered for a font resource generation, when present.
    pub fn font_bytes(&self, generation: ResourceGeneration) -> Option<&[u8]> {
        if generation.0 == 0 {
            return None;
        }
        let index = usize::try_from(generation.0).ok()?.checked_sub(1)?;
        self.fonts.get(index).map(Vec::as_slice)
    }

    /// Returns the number of registered test fonts.
    pub fn registered_font_count(&self) -> usize {
        self.fonts.len()
    }
}

impl SubstrateText<NullError> for NullText {
    type Paragraph = NullParagraph;

    fn register_font(&mut self, bytes: &[u8]) -> Result<ResourceGeneration, NullError> {
        if bytes.is_empty() {
            return Err(NullError::EmptyFont);
        }
        let generation = self.next_font_generation;
        self.next_font_generation =
            self.next_font_generation
                .checked_add(1)
                .ok_or(NullError::GenerationExhausted {
                    kind: crate::null::error::GenerationKind::Resource,
                })?;
        self.fonts.push(bytes.to_vec());
        Ok(ResourceGeneration(generation))
    }

    fn layout_paragraph(
        &mut self,
        style_runs: &[TextStyleRun],
        utf8_text: &str,
        maximum_width: f32,
    ) -> Result<Self::Paragraph, NullError> {
        validate_style_runs(style_runs, utf8_text)?;
        if !maximum_width.is_finite() || maximum_width <= 0.0 {
            return Err(NullError::InvalidMaximumWidth);
        }

        let utf8_len = u32_from_usize(utf8_text.len())?;
        let scalar_count = u32_from_usize(utf8_text.chars().count())?;

        let mut maximum_font_size: f32 = if style_runs.is_empty() { 12.0 } else { 0.0 };
        for run in style_runs {
            maximum_font_size = maximum_font_size.max(run.font_size);
        }
        let line_height = maximum_font_size * 1.2;
        if !line_height.is_finite() || line_height <= 0.0 {
            return Err(NullError::InvalidTextStyleRun);
        }

        let mut scalars = Vec::new();
        let mut boundaries = Vec::new();
        let mut lines = Vec::new();
        let mut utf16_offset = 0usize;
        let mut line_index = 0usize;
        let mut line_start = 0usize;
        let mut x = 0.0;

        for (scalar_index, (byte_start, character)) in utf8_text.char_indices().enumerate() {
            boundaries.push(TextBoundary {
                utf8: u32_from_usize(byte_start)?,
                utf16: u32_from_usize(utf16_offset)?,
            });
            let run =
                style_for_byte(style_runs, byte_start).ok_or(NullError::InternalInconsistency)?;
            let advance = if character == '\n' {
                0.0
            } else {
                run.font_size * 0.6
            };
            if !advance.is_finite() {
                return Err(NullError::InvalidTextStyleRun);
            }
            if character != '\n' && x > 0.0 && x + advance > maximum_width {
                lines.push(LineLayout {
                    start_scalar: line_start,
                    end_scalar: scalar_index,
                    width: x,
                });
                line_index += 1;
                line_start = scalar_index;
                x = 0.0;
            }
            scalars.push(ScalarLayout {
                line: line_index,
                x,
                advance,
            });
            if character == '\n' {
                lines.push(LineLayout {
                    start_scalar: line_start,
                    end_scalar: scalar_index + 1,
                    width: x,
                });
                line_index += 1;
                line_start = scalar_index + 1;
                x = 0.0;
            } else {
                x += advance;
                if !x.is_finite() {
                    return Err(NullError::TextTooLarge);
                }
            }
            utf16_offset += character.len_utf16();
        }

        boundaries.push(TextBoundary {
            utf8: utf8_len,
            utf16: u32_from_usize(utf16_offset)?,
        });
        lines.push(LineLayout {
            start_scalar: line_start,
            end_scalar: usize_from_u32(scalar_count)?,
            width: x,
        });

        let width = lines
            .iter()
            .fold(0.0_f32, |maximum, line| maximum.max(line.width));
        let height = line_height * lines.len() as f32;
        if !height.is_finite() {
            return Err(NullError::TextTooLarge);
        }

        Ok(NullParagraph {
            text: utf8_text.to_owned(),
            style_runs: style_runs.to_vec(),
            maximum_width,
            line_height,
            width,
            height,
            scalar_count,
            scalars,
            lines,
            boundaries,
        })
    }

    fn caret_rect(
        &self,
        paragraph: &Self::Paragraph,
        position: TextIndex,
        affinity: TextAffinity,
    ) -> Result<Rect, NullError> {
        let position = position_from_index(paragraph, position)?;
        let (x, y) = position_xy(paragraph, position, affinity)?;
        Ok(Rect {
            origin: Point { x, y },
            size: crate::contract::Size {
                width: 1.0,
                height: paragraph.line_height,
            },
        })
    }

    fn selection_rects(
        &self,
        paragraph: &Self::Paragraph,
        range: TextRange,
        output: &mut [Rect],
    ) -> Result<usize, NullError> {
        let start = position_from_index(paragraph, range.start)?;
        let end = position_from_index(paragraph, range.end)?;
        if start > end {
            return Err(NullError::InvalidTextRange);
        }
        if start == end {
            return Ok(0);
        }

        let mut rectangles = Vec::new();
        for (line_index, line) in paragraph.lines.iter().enumerate() {
            let line_start = u32_from_usize(line.start_scalar)?;
            let line_end = u32_from_usize(line.end_scalar)?;
            let selected_start = start.max(line_start);
            let selected_end = end.min(line_end);
            if selected_start < selected_end {
                let start_x = x_in_line(paragraph, line_index, selected_start)?;
                let end_x = x_in_line(paragraph, line_index, selected_end)?;
                let width = end_x - start_x;
                if width > 0.0 {
                    rectangles.push(Rect {
                        origin: Point {
                            x: start_x,
                            y: line_index as f32 * paragraph.line_height,
                        },
                        size: crate::contract::Size {
                            width,
                            height: paragraph.line_height,
                        },
                    });
                }
            }
        }

        for (slot, rectangle) in output.iter_mut().zip(rectangles.iter()) {
            *slot = *rectangle;
        }
        Ok(rectangles.len())
    }

    fn hit_test(&self, paragraph: &Self::Paragraph, point: Point) -> Result<TextHit, NullError> {
        crate::null::scene::validate_point(&point)?;
        let inside = point.x >= 0.0
            && point.y >= 0.0
            && point.x <= paragraph.width
            && point.y <= paragraph.height;
        let line_index = hit_line(paragraph, point.y);
        let line = paragraph
            .lines
            .get(line_index)
            .ok_or(NullError::InternalInconsistency)?;
        let x = if point.x < 0.0 {
            0.0
        } else if point.x > line.width {
            line.width
        } else {
            point.x
        };

        let mut hit_scalar = line.end_scalar;
        let mut affinity = TextAffinity::Upstream;
        if line.end_scalar > line.start_scalar {
            let last_scalar = paragraph
                .scalars
                .get(line.end_scalar - 1)
                .ok_or(NullError::InternalInconsistency)?;
            if last_scalar.advance == 0.0 {
                hit_scalar = line.end_scalar - 1;
            }
        }
        let mut line_has_glyphs = false;
        for scalar_index in line.start_scalar..line.end_scalar {
            let scalar = paragraph
                .scalars
                .get(scalar_index)
                .ok_or(NullError::InternalInconsistency)?;
            if scalar.advance > 0.0 {
                line_has_glyphs = true;
                if x < scalar.x + scalar.advance * 0.5 {
                    hit_scalar = scalar_index;
                    affinity = TextAffinity::Downstream;
                    break;
                }
            }
        }
        if !line_has_glyphs {
            hit_scalar = line.start_scalar;
            affinity = TextAffinity::Downstream;
        }
        let hit_index = u32_from_usize(hit_scalar)?;
        Ok(TextHit {
            index: TextIndex::Logical(hit_index),
            affinity,
            grapheme_boundary: true,
            inside,
        })
    }

    fn convert_index(
        &self,
        paragraph: &Self::Paragraph,
        index: TextIndex,
        target_unit: TextIndexUnit,
    ) -> Result<TextIndex, NullError> {
        let position = position_from_index(paragraph, index)?;
        let boundary_index = usize_from_u32(position)?;
        let boundary = paragraph
            .boundaries
            .get(boundary_index)
            .ok_or(NullError::InvalidTextIndex)?;
        match target_unit {
            TextIndexUnit::Utf8Bytes => Ok(TextIndex::Utf8Bytes(boundary.utf8)),
            TextIndexUnit::Utf16Units => Ok(TextIndex::Utf16Units(boundary.utf16)),
            TextIndexUnit::Grapheme => Ok(TextIndex::Grapheme(position)),
            TextIndexUnit::Logical => Ok(TextIndex::Logical(position)),
        }
    }
}

fn validate_style_runs(style_runs: &[TextStyleRun], utf8_text: &str) -> Result<(), NullError> {
    let text_len = u32_from_usize(utf8_text.len())?;
    if utf8_text.is_empty() {
        for run in style_runs {
            validate_style_run(run, text_len, utf8_text)?;
        }
        return Ok(());
    }
    if style_runs.is_empty() {
        return Err(NullError::InvalidTextStyleRun);
    }

    let mut expected_start = 0;
    for run in style_runs {
        validate_style_run(run, text_len, utf8_text)?;
        if run.start_utf8 != expected_start || run.start_utf8 == run.end_utf8 {
            return Err(NullError::InvalidTextStyleRun);
        }
        expected_start = run.end_utf8;
    }
    if expected_start != text_len {
        return Err(NullError::InvalidTextStyleRun);
    }
    Ok(())
}

fn validate_style_run(run: &TextStyleRun, text_len: u32, utf8_text: &str) -> Result<(), NullError> {
    if run.start_utf8 > run.end_utf8 || run.end_utf8 > text_len {
        return Err(NullError::InvalidTextStyleRun);
    }
    let start = usize::try_from(run.start_utf8).map_err(|_| NullError::InvalidTextStyleRun)?;
    let end = usize::try_from(run.end_utf8).map_err(|_| NullError::InvalidTextStyleRun)?;
    if !utf8_text.is_char_boundary(start) || !utf8_text.is_char_boundary(end) {
        return Err(NullError::InvalidTextStyleRun);
    }
    if !run.font_size.is_finite() || run.font_size <= 0.0 {
        return Err(NullError::InvalidTextStyleRun);
    }
    validate_color(&run.color).map_err(|_| NullError::InvalidTextStyleRun)
}

fn style_for_byte(style_runs: &[TextStyleRun], byte: usize) -> Option<&TextStyleRun> {
    let byte = u32::try_from(byte).ok()?;
    style_runs
        .iter()
        .find(|run| run.start_utf8 <= byte && byte < run.end_utf8)
}

fn position_from_index(paragraph: &NullParagraph, index: TextIndex) -> Result<u32, NullError> {
    match index {
        TextIndex::Utf8Bytes(value) => paragraph
            .boundaries
            .iter()
            .position(|boundary| boundary.utf8 == value)
            .map_or(Err(NullError::InvalidTextIndex), |position| {
                u32_from_usize(position).map_err(|_| NullError::InvalidTextIndex)
            }),
        TextIndex::Utf16Units(value) => paragraph
            .boundaries
            .iter()
            .position(|boundary| boundary.utf16 == value)
            .map_or(Err(NullError::InvalidTextIndex), |position| {
                u32_from_usize(position).map_err(|_| NullError::InvalidTextIndex)
            }),
        TextIndex::Grapheme(value) => {
            if value <= paragraph.scalar_count {
                Ok(value)
            } else {
                Err(NullError::InvalidTextIndex)
            }
        }
        TextIndex::Logical(value) => {
            if value <= paragraph.scalar_count {
                Ok(value)
            } else {
                Err(NullError::InvalidTextIndex)
            }
        }
    }
}

fn position_xy(
    paragraph: &NullParagraph,
    position: u32,
    affinity: TextAffinity,
) -> Result<(f32, f32), NullError> {
    let position_index = usize_from_u32(position)?;
    let mut first_ending_line = None;
    let mut last_starting_line = None;
    for (line_index, line) in paragraph.lines.iter().enumerate() {
        if line.end_scalar == position_index && first_ending_line.is_none() {
            first_ending_line = Some(line_index);
        }
        if line.start_scalar == position_index {
            last_starting_line = Some(line_index);
        }
    }

    if let (Some(ending_line), Some(starting_line)) = (first_ending_line, last_starting_line) {
        return match affinity {
            TextAffinity::Upstream => line_end_xy(paragraph, ending_line),
            TextAffinity::Downstream => line_start_xy(paragraph, starting_line),
        };
    }

    if position >= paragraph.scalar_count {
        let line_index = paragraph
            .lines
            .len()
            .checked_sub(1)
            .ok_or(NullError::InternalInconsistency)?;
        line_end_xy(paragraph, line_index)
    } else {
        let scalar = paragraph
            .scalars
            .get(position_index)
            .ok_or(NullError::InvalidTextIndex)?;
        Ok((scalar.x, scalar.line as f32 * paragraph.line_height))
    }
}

fn line_start_xy(paragraph: &NullParagraph, line_index: usize) -> Result<(f32, f32), NullError> {
    paragraph
        .lines
        .get(line_index)
        .map(|_| (0.0, line_index as f32 * paragraph.line_height))
        .ok_or(NullError::InternalInconsistency)
}

fn line_end_xy(paragraph: &NullParagraph, line_index: usize) -> Result<(f32, f32), NullError> {
    paragraph
        .lines
        .get(line_index)
        .map(|line| (line.width, line_index as f32 * paragraph.line_height))
        .ok_or(NullError::InternalInconsistency)
}

fn x_in_line(
    paragraph: &NullParagraph,
    line_index: usize,
    position: u32,
) -> Result<f32, NullError> {
    let line = paragraph
        .lines
        .get(line_index)
        .ok_or(NullError::InternalInconsistency)?;
    let position_index = usize_from_u32(position)?;
    if position_index == line.end_scalar {
        Ok(line.width)
    } else {
        paragraph
            .scalars
            .get(position_index)
            .map(|scalar| scalar.x)
            .ok_or(NullError::InvalidTextIndex)
    }
}

fn hit_line(paragraph: &NullParagraph, y: f32) -> usize {
    let last_line = paragraph.lines.len().saturating_sub(1);
    if y < 0.0 {
        return 0;
    }
    let mut selected = last_line;
    for (line_index, _) in paragraph.lines.iter().enumerate() {
        let line_top = line_index as f32 * paragraph.line_height;
        if y < line_top + paragraph.line_height {
            selected = line_index;
            break;
        }
    }
    selected
}

fn u32_from_usize(value: usize) -> Result<u32, NullError> {
    u32::try_from(value).map_err(|_| NullError::TextTooLarge)
}

fn usize_from_u32(value: u32) -> Result<usize, NullError> {
    usize::try_from(value).map_err(|_| NullError::InvalidTextIndex)
}
