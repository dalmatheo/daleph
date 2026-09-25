use super::types::Error;
use std::sync::Arc;
use system_tray::client::{ActivateRequest, Client};

#[derive(Debug, Clone)]
pub struct Tray {
    client: Arc<Client>,
}

impl Tray {
    pub(super) fn new(client: Arc<Client>) -> Self {
        Self { client }
    }

    pub async fn activate(&self, address: &str, x: i32, y: i32) -> Result<(), Error> {
        self.client
            .activate(ActivateRequest::Default {
                address: address.to_string(),
                x,
                y,
            })
            .await
    }

    pub async fn secondary_activate(&self, address: &str, x: i32, y: i32) -> Result<(), Error> {
        self.client
            .activate(ActivateRequest::Secondary {
                address: address.to_string(),
                x,
                y,
            })
            .await
    }

    pub async fn activate_menu_item(
        &self,
        address: &str,
        menu_path: &str,
        id: i32,
    ) -> Result<(), Error> {
        self.client
            .activate(ActivateRequest::MenuItem {
                address: address.to_string(),
                menu_path: menu_path.to_string(),
                submenu_id: id,
            })
            .await
    }

    pub async fn about_to_show(
        &self,
        address: &str,
        menu_path: &str,
        id: i32,
    ) -> Result<bool, Error> {
        self.client
            .about_to_show_menuitem(address.to_string(), menu_path.to_string(), id)
            .await
    }
}
