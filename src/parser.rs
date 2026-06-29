// src/parser.rs

use crate::types::{TacticalTelemetry, TacticalMsgType, AvionicsError, CommandPayload};

/// Deserializes incoming cleartext arrays cleanly via fixed-position bit shifting
pub fn parse_stanag_frame(asset_id: u32, buffer: &[u8; 16]) -> Result<TacticalTelemetry, AvionicsError> {
    let msg_id_byte = buffer[0];

    let msg_type = match msg_id_byte {
        0x0A => TacticalMsgType::VehicleStateReport,
        0x0C => TacticalMsgType::CommandAcknowledgement,
        _ => return Err(AvionicsError::SerializationError),
    };

    // Explicit structural decoding avoiding variable-size index mutations
    let altitude_mm = ((buffer[1] as u32) << 24)
                    | ((buffer[2] as u32) << 16)
                    | ((buffer[3] as u32) << 8)
                    | (buffer[4] as u32);

    Ok(TacticalTelemetry { asset_id, msg_type, altitude_mm })
}

/// Serializes command frames directly into fixed stack slices avoiding heap allocations
pub fn serialize_command(cmd: &CommandPayload, out_frame: &mut [u8; 7]) {
    let magic = 0xFDu8;
    let payload_len = 2u8;
    let msg_id = 0x88u8;

    out_frame[0] = magic;
    out_frame[1] = payload_len;
    out_frame[2] = msg_id;
    out_frame[3] = cmd.sequence_id;
    out_frame[4] = cmd.command_type;

    // Calculate a deterministic inline checksum
    let mut sum: u32 = 0;
    for i in 0..5 {
        sum = sum.wrapping_add(out_frame[i] as u32);
    }
    let checksum = (sum & 0xFFFF) as u16;
    let checksum_bytes = checksum.to_le_bytes();

    out_frame[5] = checksum_bytes[0];
    out_frame[6] = checksum_bytes[1];
}