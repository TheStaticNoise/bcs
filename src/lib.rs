//! bcs standard defines
//!

use std::collections::{BTreeMap, HashSet};
use bluer::{AddressType, Modalias, Uuid};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub address_type: AddressType,
    pub name: Option<String>,
    pub icon: Option<String>,
    pub class: Option<u32>,
    pub uuids: Option<HashSet<Uuid>>,
    pub paired: bool,
    pub connected: bool,
    pub trusted: bool,
    pub modalias: Option<Modalias>,
    pub rssi: Option<i16>,
    pub tx_power: Option<i16>,
    pub manufacturer_data: BTreeMap<u16, Vec<u8>>,
    pub service_data: BTreeMap<Uuid, Vec<u8>>,
    pub completed: bool,
}

#[derive(Debug, Clone)]
pub struct AdapterInfo {
    pub address: String,
    pub address_type: String,
    pub alias: String,
    pub modalias: Option<bluer::Modalias>,

    pub powered: bool,
    pub discoverable: bool,
    pub pairable: bool,

    pub uuids: Vec<String>,

    pub active_advertising_instances: u8,
    pub supported_advertising_instances: u8,
    pub supported_advertising_system_includes: std::collections::BTreeSet<bluer::adv::Feature>,
    pub supported_advertising_capabilities: Option<bluer::adv::Capabilities>,
    pub supported_advertising_features: Option<std::collections::BTreeSet<bluer::adv::PlatformFeature>>,
    pub completed: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
enum ResponseKind {
    Status,
    DeviceList,
    Info,
    Error,
}
