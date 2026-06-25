#[derive(Clone, Copy)]
pub enum UpAxis {
    X,
    Y,
    Z
}

pub struct EngineConfig {
    up_axis: UpAxis
}

pub struct EngineConfigBuilder {
    selected_up_axis: Option<UpAxis>
}

impl EngineConfigBuilder {
    pub fn new() -> Self {
        EngineConfigBuilder { 
            selected_up_axis: None 
        }
    }

    pub fn up_axis(&mut self, axis: UpAxis) -> &mut Self {
        self.selected_up_axis = Some(axis);
        self
    }

    pub fn build(&mut self) -> EngineConfig {
        EngineConfig { 
            up_axis:  match self.selected_up_axis {
                Some(axis) => axis,
                None => UpAxis::Y
            }
        }
    }
}