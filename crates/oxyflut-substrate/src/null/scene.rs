use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::Arc;

use crate::contract::{Paint, PaintSource, Path, PixelSize, Point, Rect, SceneBuilder, Transform};
use crate::null::error::NullError;
use crate::null::text::NullParagraph;

/// An immutable decoded texture owned by the null substrate.
///
/// The texture stores tightly packed pixels exactly as validated by texture realization. It is immutable and safe to share across execution domains.
#[derive(Clone, Debug)]
pub struct NullTexture {
    generation: crate::contract::ResourceGeneration,
    size: PixelSize,
    pixels: Arc<[u8]>,
}

impl NullTexture {
    pub(crate) fn new(
        generation: crate::contract::ResourceGeneration,
        size: PixelSize,
        pixels: Vec<u8>,
    ) -> Self {
        Self {
            generation,
            size,
            pixels: Arc::from(pixels),
        }
    }

    /// Returns the owning resource generation.
    pub fn generation(&self) -> crate::contract::ResourceGeneration {
        self.generation
    }

    /// Returns the texture size in physical pixels.
    pub fn size(&self) -> PixelSize {
        self.size
    }

    /// Returns the tightly packed source pixels.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
}

/// An immutable recorded null-substrate scene.
///
/// Scenes are safe to share across execution domains. The null headless rasterizer intentionally rasterizes only directly recorded solid rectangles; all other validated commands are retained for ownership and sequencing tests without claiming production rendering semantics.
#[derive(Clone, Debug)]
pub struct NullScene {
    inner: Arc<SceneData>,
}

impl NullScene {
    pub(crate) fn new(commands: Vec<SceneCommand>) -> Self {
        Self {
            inner: Arc::new(SceneData { commands }),
        }
    }

    pub(crate) fn commands(&self) -> &[SceneCommand] {
        &self.inner.commands
    }

    /// Returns the number of recorded top-level scene commands.
    pub fn operation_count(&self) -> usize {
        self.inner.commands.len()
    }

    /// Returns true when no top-level commands were recorded.
    pub fn is_empty(&self) -> bool {
        self.inner.commands.is_empty()
    }
}

#[derive(Debug)]
struct SceneData {
    commands: Vec<SceneCommand>,
}

#[derive(Clone, Debug)]
pub(crate) struct ClipShape {
    pub(crate) bounds: Rect,
    pub(crate) transform: Transform,
}

#[derive(Clone, Debug)]
pub(crate) enum SceneCommand {
    Rect {
        bounds: Rect,
        transform: Transform,
        clips: Vec<ClipShape>,
        paint: Paint,
    },
    Path {
        path: Path,
        transform: Transform,
        clips: Vec<ClipShape>,
        paint: Paint,
    },
    Texture {
        texture: NullTexture,
        destination: Rect,
        transform: Transform,
        clips: Vec<ClipShape>,
        paint: Paint,
    },
    Picture {
        picture: NullScene,
        transform: Transform,
        clips: Vec<ClipShape>,
    },
    Paragraph {
        paragraph: NullParagraph,
        origin: Point,
        transform: Transform,
        clips: Vec<ClipShape>,
    },
    BeginLayer {
        bounds: Rect,
        transform: Transform,
        clips: Vec<ClipShape>,
        paint: Paint,
    },
    EndLayer,
}

#[derive(Clone, Debug)]
struct SceneState {
    transform: Transform,
    clips: Vec<ClipShape>,
}

/// Records immutable null-substrate scenes.
///
/// This mutable recorder is structurally confined to its owner execution domain. `build` consumes it, so a builder can be finished exactly once by construction.
#[derive(Debug)]
pub struct NullSceneBuilder {
    state: SceneState,
    saves: Vec<SceneState>,
    layer_depth: usize,
    commands: Vec<SceneCommand>,
    domain_marker: PhantomData<Rc<()>>,
}

impl NullSceneBuilder {
    pub(crate) fn new() -> Self {
        Self {
            state: SceneState {
                transform: identity_transform(),
                clips: Vec::new(),
            },
            saves: Vec::new(),
            layer_depth: 0,
            commands: Vec::new(),
            domain_marker: PhantomData,
        }
    }
}

impl SceneBuilder<NullError> for NullSceneBuilder {
    type Scene = NullScene;
    type Texture = NullTexture;
    type Paragraph = NullParagraph;

    fn save(&mut self) -> Result<(), NullError> {
        self.saves.push(self.state.clone());
        Ok(())
    }

    fn restore(&mut self) -> Result<(), NullError> {
        match self.saves.pop() {
            Some(state) => {
                self.state = state;
                Ok(())
            }
            None => Err(NullError::RestoreWithoutSave),
        }
    }

    fn transform(&mut self, transform: Transform) -> Result<(), NullError> {
        validate_transform(&transform)?;
        let combined = concat_transforms(self.state.transform, transform);
        validate_transform(&combined)?;
        self.state.transform = combined;
        Ok(())
    }

    fn clip_rect(&mut self, bounds: Rect) -> Result<(), NullError> {
        validate_rect(&bounds)?;
        self.state.clips.push(ClipShape {
            bounds,
            transform: self.state.transform,
        });
        Ok(())
    }

    fn clip_path(&mut self, path: &Path) -> Result<(), NullError> {
        validate_path(path)?;
        let bounds = path_bounds(path).unwrap_or(Rect {
            origin: Point { x: 0.0, y: 0.0 },
            size: crate::contract::Size {
                width: 0.0,
                height: 0.0,
            },
        });
        self.state.clips.push(ClipShape {
            bounds,
            transform: self.state.transform,
        });
        Ok(())
    }

    fn draw_rect(&mut self, bounds: Rect, paint: &Paint) -> Result<(), NullError> {
        validate_rect(&bounds)?;
        validate_paint(paint)?;
        self.commands.push(SceneCommand::Rect {
            bounds,
            transform: self.state.transform,
            clips: self.state.clips.clone(),
            paint: paint.clone(),
        });
        Ok(())
    }

    fn draw_path(&mut self, path: &Path, paint: &Paint) -> Result<(), NullError> {
        validate_path(path)?;
        validate_paint(paint)?;
        self.commands.push(SceneCommand::Path {
            path: path.clone(),
            transform: self.state.transform,
            clips: self.state.clips.clone(),
            paint: paint.clone(),
        });
        Ok(())
    }

    fn draw_texture(
        &mut self,
        texture: &Self::Texture,
        destination: Rect,
        paint: &Paint,
    ) -> Result<(), NullError> {
        validate_rect(&destination)?;
        validate_paint(paint)?;
        self.commands.push(SceneCommand::Texture {
            texture: texture.clone(),
            destination,
            transform: self.state.transform,
            clips: self.state.clips.clone(),
            paint: paint.clone(),
        });
        Ok(())
    }

    fn draw_picture(
        &mut self,
        picture: &Self::Scene,
        transform: Transform,
    ) -> Result<(), NullError> {
        validate_transform(&transform)?;
        let combined = concat_transforms(self.state.transform, transform);
        validate_transform(&combined)?;
        self.commands.push(SceneCommand::Picture {
            picture: picture.clone(),
            transform: combined,
            clips: self.state.clips.clone(),
        });
        Ok(())
    }

    fn draw_paragraph(
        &mut self,
        paragraph: &Self::Paragraph,
        origin: Point,
    ) -> Result<(), NullError> {
        validate_point(&origin)?;
        self.commands.push(SceneCommand::Paragraph {
            paragraph: paragraph.clone(),
            origin,
            transform: self.state.transform,
            clips: self.state.clips.clone(),
        });
        Ok(())
    }

    fn begin_layer(&mut self, bounds: Rect, paint: &Paint) -> Result<(), NullError> {
        validate_rect(&bounds)?;
        validate_paint(paint)?;
        self.layer_depth = self
            .layer_depth
            .checked_add(1)
            .ok_or(NullError::InternalInconsistency)?;
        self.commands.push(SceneCommand::BeginLayer {
            bounds,
            transform: self.state.transform,
            clips: self.state.clips.clone(),
            paint: paint.clone(),
        });
        Ok(())
    }

    fn end_layer(&mut self) -> Result<(), NullError> {
        if self.layer_depth == 0 {
            return Err(NullError::EndLayerWithoutLayer);
        }
        self.layer_depth -= 1;
        self.commands.push(SceneCommand::EndLayer);
        Ok(())
    }

    fn build(self) -> Result<Self::Scene, NullError> {
        if self.layer_depth != 0 {
            return Err(NullError::UnfinishedLayers {
                depth: self.layer_depth,
            });
        }
        Ok(NullScene::new(self.commands))
    }
}

pub(crate) fn identity_transform() -> Transform {
    Transform([
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ])
}

pub(crate) fn validate_point(point: &Point) -> Result<(), NullError> {
    if point.x.is_finite() && point.y.is_finite() {
        Ok(())
    } else {
        Err(NullError::InvalidPoint)
    }
}

pub(crate) fn validate_rect(rect: &Rect) -> Result<(), NullError> {
    validate_point(&rect.origin)?;
    if rect.size.width.is_finite()
        && rect.size.height.is_finite()
        && rect.size.width >= 0.0
        && rect.size.height >= 0.0
    {
        Ok(())
    } else {
        Err(NullError::InvalidRect)
    }
}

pub(crate) fn validate_transform(transform: &Transform) -> Result<(), NullError> {
    if transform.0.iter().all(|component| component.is_finite()) {
        Ok(())
    } else {
        Err(NullError::InvalidTransform)
    }
}

pub(crate) fn validate_color(color: &crate::contract::Color) -> Result<(), NullError> {
    let components = [color.red, color.green, color.blue, color.alpha];
    if components
        .iter()
        .all(|component| component.is_finite() && *component >= 0.0 && *component <= 1.0)
    {
        Ok(())
    } else {
        Err(NullError::InvalidPaint)
    }
}

pub(crate) fn validate_paint(paint: &Paint) -> Result<(), NullError> {
    match &paint.source {
        PaintSource::Solid(color) => validate_color(color)?,
        PaintSource::LinearGradient { start, end, stops } => {
            validate_point(start)?;
            validate_point(end)?;
            if stops.len() < 2 {
                return Err(NullError::InvalidPaint);
            }
            let mut previous_offset = 0.0;
            for (index, stop) in stops.iter().enumerate() {
                if !stop.offset.is_finite()
                    || stop.offset < 0.0
                    || stop.offset > 1.0
                    || (index > 0 && stop.offset < previous_offset)
                {
                    return Err(NullError::InvalidPaint);
                }
                validate_color(&stop.color)?;
                previous_offset = stop.offset;
            }
        }
    }
    if let Some(effect) = paint.effect {
        match effect {
            crate::contract::ImageEffect::Blur { sigma_x, sigma_y } => {
                if !sigma_x.is_finite() || !sigma_y.is_finite() || sigma_x < 0.0 || sigma_y < 0.0 {
                    return Err(NullError::InvalidPaint);
                }
            }
            crate::contract::ImageEffect::ColorMatrix(matrix) => {
                if !matrix.iter().all(|component| component.is_finite()) {
                    return Err(NullError::InvalidPaint);
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn validate_path(path: &Path) -> Result<(), NullError> {
    if path
        .points
        .iter()
        .all(|point| point.x.is_finite() && point.y.is_finite())
    {
        Ok(())
    } else {
        Err(NullError::InvalidPath)
    }
}

fn path_bounds(path: &Path) -> Option<Rect> {
    let first = path.points.first()?;
    let mut minimum_x = first.x;
    let mut maximum_x = first.x;
    let mut minimum_y = first.y;
    let mut maximum_y = first.y;
    for point in &path.points {
        minimum_x = minimum_x.min(point.x);
        maximum_x = maximum_x.max(point.x);
        minimum_y = minimum_y.min(point.y);
        maximum_y = maximum_y.max(point.y);
    }
    Some(Rect {
        origin: Point {
            x: minimum_x,
            y: minimum_y,
        },
        size: crate::contract::Size {
            width: maximum_x - minimum_x,
            height: maximum_y - minimum_y,
        },
    })
}

pub(crate) fn concat_transforms(first: Transform, second: Transform) -> Transform {
    let mut output = [0.0; 16];
    for column in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0;
            for index in 0..4 {
                sum += first.0[index * 4 + row] * second.0[column * 4 + index];
            }
            output[column * 4 + row] = sum;
        }
    }
    Transform(output)
}

pub(crate) fn transform_point(transform: Transform, point: Point) -> Point {
    Point {
        x: transform.0[0] * point.x + transform.0[4] * point.y + transform.0[12],
        y: transform.0[1] * point.x + transform.0[5] * point.y + transform.0[13],
    }
}

pub(crate) fn transformed_rect_bounds(bounds: Rect, transform: Transform) -> Rect {
    let corners = [
        bounds.origin,
        Point {
            x: bounds.origin.x + bounds.size.width,
            y: bounds.origin.y,
        },
        Point {
            x: bounds.origin.x,
            y: bounds.origin.y + bounds.size.height,
        },
        Point {
            x: bounds.origin.x + bounds.size.width,
            y: bounds.origin.y + bounds.size.height,
        },
    ];
    let first = transform_point(transform, corners[0]);
    let mut minimum_x = first.x;
    let mut maximum_x = first.x;
    let mut minimum_y = first.y;
    let mut maximum_y = first.y;
    for corner in corners {
        let transformed = transform_point(transform, corner);
        minimum_x = minimum_x.min(transformed.x);
        maximum_x = maximum_x.max(transformed.x);
        minimum_y = minimum_y.min(transformed.y);
        maximum_y = maximum_y.max(transformed.y);
    }
    Rect {
        origin: Point {
            x: minimum_x,
            y: minimum_y,
        },
        size: crate::contract::Size {
            width: maximum_x - minimum_x,
            height: maximum_y - minimum_y,
        },
    }
}
