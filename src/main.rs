fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "preview")]
    rustapp::run_preview()?;

    Ok(())
}

