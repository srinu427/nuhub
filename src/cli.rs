use nusb::MaybeFuture;

pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dev_list = nusb::list_devices().wait()?;
    for dev in dev_list {
        println!("{}__{}", dev.vendor_id(), dev.product_id());
    }
    Ok(())
}
