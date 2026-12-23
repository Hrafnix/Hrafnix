use camino::Utf8PathBuf;
use hrafnix_domain::constant::{
    self, BackgroundDecorationKind, Dimension, FontSize, ForegroundDecorationKind, ImageDecoration,
    ImageFit, Position, TextDecoration,
};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;

/// Parses an image fit mode name into [`ImageFit`].
fn parse_image_fit(fit: &str) -> PyResult<ImageFit> {
    match fit {
        "contain" => Ok(ImageFit::Contain),
        "cover" => Ok(ImageFit::Cover),
        "fill" => Ok(ImageFit::Fill),
        _ => Err(PyValueError::new_err(
            "image fit must be 'contain', 'cover', or 'fill'",
        )),
    }
}

/// A text or image decoration drawn in front of a document's contents.
#[pyclass(
    module = "hrafnix",
    name = "ForegroundDecoration",
    get_all,
    eq,
    from_py_object
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PyForegroundDecoration {
    /// Decoration identifier unique within the document.
    id: String,
    /// Drawing position `(x, y)`.
    position: (i32, i32),
    /// Drawing dimensions `(width, height)`.
    dimensions: (u16, u16),
    /// Content kind: `"text"` or `"image"`.
    kind: String,
    /// Text content, if `kind == "text"`.
    text: Option<String>,
    /// Font size in hundredths of a drawing unit, if `kind == "text"`.
    font_size: Option<u16>,
    /// Image path, if `kind == "image"`.
    image_path: Option<String>,
    /// Image fit mode (`"contain"`, `"cover"`, or `"fill"`), if `kind == "image"`.
    image_fit: Option<String>,
}

#[pymethods]
impl PyForegroundDecoration {
    /// Creates a foreground text decoration.
    #[staticmethod]
    fn from_text(
        id: String,
        position: (i32, i32),
        dimensions: (u16, u16),
        text: String,
        font_size: u16,
    ) -> Self {
        Self {
            id,
            position,
            dimensions,
            kind: "text".to_owned(),
            text: Some(text),
            font_size: Some(font_size),
            image_path: None,
            image_fit: None,
        }
    }

    /// Creates a foreground image decoration.
    #[staticmethod]
    #[pyo3(signature = (id, position, dimensions, path, fit = "contain"))]
    fn from_image(
        id: String,
        position: (i32, i32),
        dimensions: (u16, u16),
        path: String,
        fit: &str,
    ) -> PyResult<Self> {
        let _ = parse_image_fit(fit)?;
        Ok(Self {
            id,
            position,
            dimensions,
            kind: "image".to_owned(),
            text: None,
            font_size: None,
            image_path: Some(path),
            image_fit: Some(fit.to_owned()),
        })
    }

    /// Sets the drawing position `(x, y)`.
    #[setter]
    const fn set_position(&mut self, position: (i32, i32)) {
        self.position = position;
    }

    /// Sets the drawing dimensions `(width, height)`.
    #[setter]
    const fn set_dimensions(&mut self, dimensions: (u16, u16)) {
        self.dimensions = dimensions;
    }

    /// Sets the text content on a `"text"` foreground decoration.
    #[setter]
    fn set_text(&mut self, text: String) -> PyResult<()> {
        if self.kind != "text" {
            return Err(PyTypeError::new_err(
                "text can only be set on a 'text' ForegroundDecoration",
            ));
        }
        self.text = Some(text);
        Ok(())
    }

    /// Sets the font size on a `"text"` foreground decoration.
    #[setter]
    fn set_font_size(&mut self, font_size: u16) -> PyResult<()> {
        if self.kind != "text" {
            return Err(PyTypeError::new_err(
                "font_size can only be set on a 'text' ForegroundDecoration",
            ));
        }
        self.font_size = Some(font_size);
        Ok(())
    }

    /// Sets the image path on an `"image"` foreground decoration.
    #[setter]
    fn set_image_path(&mut self, path: String) -> PyResult<()> {
        if self.kind != "image" {
            return Err(PyTypeError::new_err(
                "image_path can only be set on an 'image' ForegroundDecoration",
            ));
        }
        self.image_path = Some(path);
        Ok(())
    }

    /// Sets the image fit mode on an `"image"` foreground decoration.
    #[setter]
    fn set_image_fit(&mut self, fit: &str) -> PyResult<()> {
        if self.kind != "image" {
            return Err(PyTypeError::new_err(
                "image_fit can only be set on an 'image' ForegroundDecoration",
            ));
        }
        let _ = parse_image_fit(fit)?;
        self.image_fit = Some(fit.to_owned());
        Ok(())
    }

    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        if self.kind == "text" {
            format!(
                "ForegroundDecoration.from_text({:?}, {:?}, {:?}, {:?}, {})",
                self.id,
                self.position,
                self.dimensions,
                self.text.as_deref().unwrap_or_default(),
                self.font_size.unwrap_or_default()
            )
        } else {
            format!(
                "ForegroundDecoration.from_image({:?}, {:?}, {:?}, {:?}, {:?})",
                self.id,
                self.position,
                self.dimensions,
                self.image_path.as_deref().unwrap_or_default(),
                self.image_fit.as_deref().unwrap_or("contain")
            )
        }
    }
}

impl PyForegroundDecoration {
    /// Converts a domain foreground decoration into its Python representation.
    pub(super) fn from_domain(decoration: &constant::ForegroundDecoration) -> Self {
        let (kind, text, font_size, image_path, image_fit) = match decoration.kind() {
            ForegroundDecorationKind::Text(item) => (
                "text".to_owned(),
                Some(item.text().to_string()),
                Some(item.font_size().size()),
                None,
                None,
            ),
            ForegroundDecorationKind::Image(item) => (
                "image".to_owned(),
                None,
                None,
                Some(item.path().to_string()),
                Some(
                    match item.fit() {
                        ImageFit::Contain => "contain",
                        ImageFit::Cover => "cover",
                        ImageFit::Fill => "fill",
                    }
                    .to_owned(),
                ),
            ),
        };
        Self {
            id: decoration.id().to_string(),
            position: (decoration.position().x(), decoration.position().y()),
            dimensions: (
                decoration.dimensions().width(),
                decoration.dimensions().height(),
            ),
            kind,
            text,
            font_size,
            image_path,
            image_fit,
        }
    }

    /// Converts this Python decoration into a constant domain snapshot.
    pub(super) fn to_domain(&self) -> PyResult<constant::ForegroundDecoration> {
        let kind = match self.kind.as_str() {
            "text" => ForegroundDecorationKind::Text(TextDecoration::new(
                self.text.as_deref().unwrap_or_default().into(),
                FontSize::new(self.font_size.unwrap_or_default()),
            )),
            "image" => ForegroundDecorationKind::Image(ImageDecoration::new(
                Utf8PathBuf::from(self.image_path.as_deref().unwrap_or_default()),
                parse_image_fit(self.image_fit.as_deref().unwrap_or("contain"))?,
            )),
            other => {
                return Err(PyValueError::new_err(format!(
                    "unknown foreground decoration kind '{other}'"
                )));
            }
        };
        Ok(constant::ForegroundDecoration::new(
            self.id.as_str().into(),
            Position::new(self.position.0, self.position.1),
            Dimension::new(self.dimensions.0, self.dimensions.1),
            kind,
        ))
    }
}

/// A shape decoration drawn behind a document's contents.
#[pyclass(
    module = "hrafnix",
    name = "BackgroundDecoration",
    get_all,
    eq,
    from_py_object
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PyBackgroundDecoration {
    /// Decoration identifier unique within the document.
    id: String,
    /// Drawing position `(x, y)`.
    position: (i32, i32),
    /// Drawing dimensions `(width, height)`.
    dimensions: (u16, u16),
    /// Shape kind: `"frame"`.
    kind: String,
}

#[pymethods]
impl PyBackgroundDecoration {
    /// Creates a rectangular outline background frame decoration.
    #[staticmethod]
    fn from_frame(id: String, position: (i32, i32), dimensions: (u16, u16)) -> Self {
        Self {
            id,
            position,
            dimensions,
            kind: "frame".to_owned(),
        }
    }

    /// Sets the drawing position `(x, y)`.
    #[setter]
    const fn set_position(&mut self, position: (i32, i32)) {
        self.position = position;
    }

    /// Sets the drawing dimensions `(width, height)`.
    #[setter]
    const fn set_dimensions(&mut self, dimensions: (u16, u16)) {
        self.dimensions = dimensions;
    }

    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        format!(
            "BackgroundDecoration.from_frame({:?}, {:?}, {:?})",
            self.id, self.position, self.dimensions
        )
    }
}

impl PyBackgroundDecoration {
    /// Converts a domain background decoration into its Python representation.
    pub(super) fn from_domain(decoration: &constant::BackgroundDecoration) -> Self {
        let kind = match decoration.kind() {
            BackgroundDecorationKind::Frame => "frame".to_owned(),
        };
        Self {
            id: decoration.id().to_string(),
            position: (decoration.position().x(), decoration.position().y()),
            dimensions: (
                decoration.dimensions().width(),
                decoration.dimensions().height(),
            ),
            kind,
        }
    }

    /// Converts this Python decoration into a constant domain snapshot.
    pub(super) fn to_domain(&self) -> PyResult<constant::BackgroundDecoration> {
        let kind = match self.kind.as_str() {
            "frame" => BackgroundDecorationKind::Frame,
            other => {
                return Err(PyValueError::new_err(format!(
                    "unknown background decoration kind '{other}'"
                )));
            }
        };
        Ok(constant::BackgroundDecoration::new(
            self.id.as_str().into(),
            Position::new(self.position.0, self.position.1),
            Dimension::new(self.dimensions.0, self.dimensions.1),
            kind,
        ))
    }
}
