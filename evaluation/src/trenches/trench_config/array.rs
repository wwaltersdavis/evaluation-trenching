use crate::trenches::trench_config::Degree;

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
