use super::CallControl;
use crate::CancelHandle;

impl CallControl {
    #[doc(hidden)]
    pub fn cancel_handle(&self) -> Option<&CancelHandle> {
        self.cancel.as_ref()
    }
}
