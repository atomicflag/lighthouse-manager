//! Control `SteamVR` Lighthouse base stations (V1 & V2) over Bluetooth LE.
//!
//! The library discovers nearby base stations, persists them to a settings file,
//! and powers them on, off, or identifies them. The `lighthouse-manager-ovr`
//! companion binary hooks into `SteamVR` to power stations automatically when the
//! runtime starts or quits.

pub mod bluetooth;
pub mod commands;
pub mod lighthouse;
pub mod protocol;
pub mod steam_vr_settings;
pub mod storage;
