use super::resend_once::ResendOnce;
use super::{rpc, Answered, ClientShared};
use ::builder::BuilderRequest;

pub(in super::super) fn client_rpc_resent_once(
    shared: &ClientShared,
    make: impl FnOnce(u64) -> BuilderRequest,
    lost: String,
) -> Answered {
    rpc(shared, make, None, None, &mut None, Some(ResendOnce::new(lost)))
}
