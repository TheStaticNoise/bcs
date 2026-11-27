//! bcs daemon !//
//! handles shit !//

use bluer::{Adapter, AdapterEvent, Address, DeviceEvent, DiscoveryFilter, DiscoveryTransport};
use futures::{StreamExt, pin_mut, stream::SelectAll};
use std::{collections::HashSet, env};
use bcs::{DeviceInfo, AdapterInfo}; 

async fn query_device(adapter: &Adapter, addr: Address, obj_ref: &mut DeviceInfo) -> bluer::Result<()> {
    let device = adapter.device(addr)?;
    obj_ref.address_type = device.address_type().await?;
    obj_ref.name = device.name().await?;
    obj_ref.icon = device.icon().await?;
    obj_ref.class = device.class().await?;
    obj_ref.uuids = Some(device.uuids().await?.unwrap_or_default());
    obj_ref.paired = device.is_paired().await?;
    obj_ref.connected = device.is_connected().await?;
    obj_ref.trusted = device.is_trusted().await?;
    obj_ref.modalias = device.modalias().await?;
    obj_ref.rssi = device.rssi().await?;
    obj_ref.tx_power = device.tx_power().await?;
    obj_ref.manufacturer_data = device.manufacturer_data()
        .await?.unwrap_or_default()
        .into_iter().collect();
    obj_ref.service_data = device.service_data().await?
        .unwrap_or_default().into_iter()
        .collect();
    obj_ref.completed = true;
    Ok(())
}
async fn adapter_properties(adapter: &Adapter, info: &mut AdapterInfo) -> bluer::Result<()> {
    info.address = adapter.address().await?.to_string();
    info.address_type = adapter.address_type().await?.to_string();
    info.alias = adapter.alias().await?;
    info.modalias = adapter.modalias().await?;
    info.powered = adapter.is_powered().await?;
    info.discoverable = adapter.is_discoverable().await?;
    info.pairable = adapter.is_pairable().await?;
    info.uuids = adapter.uuids().await?
        .unwrap_or_default().into_iter()
        .map(|uuid| uuid.to_string())
        .collect();
    info.active_advertising_instances = adapter.active_advertising_instances().await?;
    info.supported_advertising_instances = adapter.supported_advertising_instances().await?;
    info.supported_advertising_system_includes = adapter.supported_advertising_system_includes().await?;
    info.supported_advertising_capabilities = adapter.supported_advertising_capabilities().await?;
    info.supported_advertising_features = adapter.supported_advertising_features().await?;
    info.completed = true;
    Ok(())
}
async fn list_adapters(session: bluer::Session) -> bluer::Result<Vec<String>> {
    Ok(session.adapter_names().await?)
}

async fn get_default(session: &bluer::Session) -> bluer::Result<Adapter> {
    session.default_adapter().await
}

#[tokio::main]
async fn main() -> bluer::Result<()> {
    println!("bcsd - todo: everything");

    let session = bluer::Session::new().await.expect("No session available!");
    let mut current_wrapped = get_default(&session).await;
    let mut has_default = false;
    if current_wrapped.is_err() {
        println!("[info] Bystander mode! No default");
    } else {
        has_default = true;
    }
    let mut current: &Adapter = current_wrapped.as_mut().unwrap();

    if has_default {
        let res = current.set_powered(true).await; 
        if res.is_err() {
            let mut retries = 0;

            while retries < 3 {
                match current.set_powered(true).await {
                    Ok(()) => break,
                    Err(e) => {
                        retries += 1;
                        eprintln!("Failed to power adapter: {e}");

                        if retries == 3 {
                            return Err(e);
                        }
                    }
                }
            }
        };
        println!("Default adapter: {}", current.name());
        let adapters = list_adapters(session).await.unwrap();
        for adapter in adapters {
            println!("Adapter name:{}", adapter);
        }
    }
    return Ok(())
}
