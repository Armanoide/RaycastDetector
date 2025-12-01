use accessibility::{AXAttribute, AXUIElement};
use std::process::ExitCode;

fn main() -> ExitCode {
    let app_element = match AXUIElement::application_with_bundle("com.raycast.macos") {
        Ok(app_element) => app_element,
        Err(e) => {
            print!("false");
            return ExitCode::FAILURE;
        }
    };
    let windows = match app_element.attribute(&AXAttribute::windows()) {
        Ok(windows) => windows,
        Err(e) => {
            print!("false");
            return ExitCode::FAILURE;
        }
    };
    if windows.is_empty() {
        print!("false");
        return ExitCode::FAILURE;
    } else {
        print!("true");
        return ExitCode::SUCCESS;
    }
}
