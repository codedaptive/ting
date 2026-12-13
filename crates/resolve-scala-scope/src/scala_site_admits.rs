//! `ScalaSite::admits`.

use crate::scala_chain_admits::scala_chain_admits;
use crate::scala_shape::ScalaShape;
use crate::scala_site::ScalaSite;
use shared_model::Node;

impl ScalaSite<'_> {
    /// Whether the bare Scala name can mean `n` at this site (fork `isScalaMemberInScope`, `name-matcher.ts:7677-7728`):
    /// a chain link keeps what its receiver is named after (`scala_chain_admits`); a bare name keeps the rest
    /// (`admits_bare`); a line that does not write the name keeps everything.
    pub(crate) fn admits(&self, n: &Node) -> bool {
        match self.shape.get_or_init(|| ScalaShape::read(self.r, self.ctx)) {
            ScalaShape::Unread => true,
            ScalaShape::Chain(receiver) => scala_chain_admits(n, receiver, self.r, self.ctx),
            ScalaShape::Bare => self.admits_bare(n),
        }
    }
}
