use std::rc::Rc;

use nusb::MaybeFuture;
use slint::ToSharedString;

slint::include_modules!();

fn refresh_usb_devices() -> Vec<UsbDevInfo> {
    let dev_infos_vec: Vec<_> = match nusb::list_devices().wait() {
        Ok(devs) => devs
            .map(|d| UsbDevInfo {
                product_id: format!("{}", d.product_id()).into(),
                vendor_name: d
                    .manufacturer_string()
                    .map_or("NA".to_shared_string(), |s| s.to_shared_string()),
                vendor_id: format!("{}", d.vendor_id()).into(),
                product_name: d
                    .product_string()
                    .map_or("NA".to_shared_string(), |s| s.to_shared_string()),
            })
            .collect(),
        Err(_) => vec![],
    };
    dev_infos_vec
}

pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = AppWindow::new()?;
    ui.global::<Backend>().on_refresh_usb_devices(|| {
        let dev_infos_vec = refresh_usb_devices();
        let dev_infos_ptr = Rc::new(slint::VecModel::from(dev_infos_vec));
        dev_infos_ptr.clone().into()
    });
    ui.run()?;

    Ok(())
}
