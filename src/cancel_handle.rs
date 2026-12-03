//! `CancelHandle`: a flag any thread sets to cancel the calls given it. Each method sits in its own child module in
//! `cancel_handle/`, so they reach the private `cancelled` flag.

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

mod cancel;
mod is_cancelled;
mod new;

/// A cancellation flag shared by every clone: `cancel` on any clone, from any thread, is seen by all of them.
#[derive(Debug, Clone, Default)]
pub struct CancelHandle {
    cancelled: Arc<AtomicBool>,
}
