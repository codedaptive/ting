pub trait Render { fn render(&self); }
mod model { pub struct Item; }
use model::Item as Local;
impl Render for Local { fn render(&self) {} }
fn incomplete( {
