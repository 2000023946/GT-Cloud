use std::sync::Arc;

use crate::app::{app::App, i_app::IApp};

#[derive(Clone)]
pub struct HandlerState {
    pub app: Arc<dyn IApp>,
}