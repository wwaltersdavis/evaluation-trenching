use crate::trenches::trench_config::{array, Line, Rectangle};

#[derive(Debug, Clone, Copy)]
pub enum Structure {
    Parallel(Line),
    Array(Rectangle, array::Configuration),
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
