/// A component that can report whether it is ready to serve traffic.
#[async_trait::async_trait]
pub trait Health: Send + Sync {
    /// Returns `Ok(())` when the component is ready, or the reason it is not.
    async fn check(&self) -> Result<(), String>;
}
