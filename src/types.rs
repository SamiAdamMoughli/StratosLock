// src/types.rs

/// System limits fixed at compile time to guarantee deterministic memory footprints
pub const MAX_TRACKED_ASSETS: usize = 32;
pub const STANAG_4586_PAYLOAD_SIZE: usize = 16;

/// High-integrity explicit error variants for DO-178C MC/DC logic coverage
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AvionicsError {
    RadioBufferEmpty,
    CryptoVerificationFailed,
    SerializationError,
    BoundaryViolation,
    KinematicRateViolation,
    RegistryFull,
}

/// STANAG 4586 Compliant Message Identifiers
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TacticalMsgType {
    VehicleStateReport = 0x0A,
    CommandAcknowledgement = 0x0C,
}

/// Fixed-size tracking profile allocated entirely within static memory
#[derive(Debug, Clone, Copy)]
pub struct FlightTrack {
    pub asset_id: u32,
    pub last_valid_altitude_mm: u32,
    pub is_active: bool,
}

/// Explicit structure representing a verified, structural telemetry state
#[derive(Debug, Clone, Copy)]
pub struct TacticalTelemetry {
    pub asset_id: u32,
    pub msg_type: TacticalMsgType,
    pub altitude_mm: u32,
}

/// Structured Outbound GCS Command Layout for serialization
#[derive(Debug, Clone, Copy)]
pub struct CommandPayload {
    pub sequence_id: u8,
    pub command_type: u8,
}