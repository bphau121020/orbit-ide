use async_channel::{Receiver, Sender};
use orbit_agent::{NativeBufferCoordinator, ToolOperation, ToolOutcome, ToolResult, ToolValue};
use std::sync::Arc;

pub(crate) struct NativeBufferRequest {
    pub operation: ToolOperation,
    pub response: Sender<ToolResult>,
}

pub(crate) struct NativeBufferBridge {
    sender: Sender<NativeBufferRequest>,
    receiver: Receiver<NativeBufferRequest>,
}

impl NativeBufferBridge {
    pub(crate) fn new(capacity: usize) -> Self {
        let (sender, receiver) = async_channel::bounded(capacity);
        Self { sender, receiver }
    }

    pub(crate) fn coordinator(&self) -> Arc<dyn NativeBufferCoordinator> {
        Arc::new(NativeBufferCoordinatorClient {
            sender: self.sender.clone(),
        })
    }

    pub(crate) fn receiver(&self) -> Receiver<NativeBufferRequest> {
        self.receiver.clone()
    }

    pub(crate) fn keepalive(&self) -> Sender<NativeBufferRequest> {
        self.sender.clone()
    }
}

struct NativeBufferCoordinatorClient {
    sender: Sender<NativeBufferRequest>,
}

impl NativeBufferCoordinator for NativeBufferCoordinatorClient {
    fn execute(&self, operation: ToolOperation) -> ToolResult {
        let (response, receiver) = async_channel::bounded(1);
        if self
            .sender
            .send_blocking(NativeBufferRequest {
                operation,
                response,
            })
            .is_err()
        {
            return ToolResult::failure(
                ToolOutcome::Unavailable,
                "native editor buffer coordinator is closed",
            );
        }
        receiver.recv_blocking().unwrap_or_else(|_| ToolResult {
            outcome: ToolOutcome::OutcomeUnknown,
            message: "native editor buffer outcome is unresolved".to_owned(),
            value: ToolValue::None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    #[test]
    fn production_coordinator_round_trips_native_buffer_operation() {
        let bridge = NativeBufferBridge::new(1);
        let receiver = bridge.receiver();
        let coordinator = bridge.coordinator();
        let worker = std::thread::spawn(move || {
            coordinator.execute(ToolOperation::ReadFile {
                path: PathBuf::from("/workspace/file.txt"),
            })
        });

        let request = receiver.recv_blocking().unwrap();
        assert!(matches!(
            request.operation,
            ToolOperation::ReadFile { path } if path.as_path() == Path::new("/workspace/file.txt")
        ));
        request
            .response
            .send_blocking(ToolResult::success(
                "native buffer read",
                ToolValue::Text("buffer text".to_owned()),
            ))
            .unwrap();

        let result = worker.join().unwrap();
        assert_eq!(result.outcome, ToolOutcome::Success);
        assert_eq!(result.value, ToolValue::Text("buffer text".to_owned()));
    }
}
