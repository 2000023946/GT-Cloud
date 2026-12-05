pub trait IResourceReader  {
    fn read_cpu(&self, path: String) -> Result<f64, String>;
    fn read_memory(&self, path: String) -> Result<f64, String>;
}