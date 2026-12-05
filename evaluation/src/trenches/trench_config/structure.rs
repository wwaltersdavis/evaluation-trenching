#[derive(Debug, Clone, Copy)]
pub enum Structure {
    Parallel(Line),
    Array(Rectangle, Configuration),
}

impl Structure {
    pub fn get_rotational_symmetry(self) -> i32 {
        match self {
            Structure::Parallel(_) => 180,
            Structure::Array(rectangle, array_configuration) => {
                if (rectangle.width == rectangle.length) && !array_configuration.separated {
                    90
                } else {
                    180
                }
            }
        }
    }
}

// TODO: Move to geo::Rect struct.
#[derive(Debug, Clone, Copy)]
pub struct Rectangle {
    pub width: f64,
    pub length: f64,
}

impl Rectangle {
    pub fn new(width: f64, length: f64) -> Self {
        Rectangle { width, length }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub width: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Degree(pub f64);

impl Degree {
    pub fn new(value: f64) -> Self {
        Degree(value)
    }
    pub fn add(&self, other: Degree) -> Self {
        Degree(self.0 + other.0)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum PatternRotationAxis {
    ByCell,
    ByColumn,
}

#[derive(Debug, Clone, Copy)]
pub struct Configuration {
    pub base_angle: Degree,
    pub alternate_angle: Degree,
    pub pattern_rotation_axis: PatternRotationAxis,
    pub separated: bool,
}
