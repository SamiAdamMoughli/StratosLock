// src/hardware.rs

use crate::types::AvionicsError;

/// Memory-Mapped I/O (MMIO) Peripheral Base Addresses
pub const TACTICAL_RADIO_RX_REG: usize = 0x4000_1000; // Hardware address for MIDS/Link 16 Bus
pub const TACTICAL_RADIO_TX_REG: usize = 0x4000_1004;
pub const TYPE_1_CRYPTO_BASE:   usize = 0x4000_2000; // NSA Type 1 Co-Processor Base
pub const HARDWARE_ZEROIZE_REGISTER: usize = 0x4000_20A0;
pub const SYSTEM_RESET_REGISTER: usize = 0x4000_0004;

/// Ingests a raw data frame directly out of the transceiver hardware register pipeline
pub fn read_tactical_bus(out_buffer: &mut [u8; 16]) -> Result<u32, AvionicsError> {
    unsafe {
        let status = core::ptr::read_volatile(TACTICAL_RADIO_RX_REG as *const u32);
        if status == 0 {
            return Err(AvionicsError::RadioBufferEmpty);
        }

        // Block-copy data packet streaming over physical pins
        let src_ptr = TACTICAL_RADIO_RX_REG as *const u8;
        core::ptr::copy_nonoverlapping(src_ptr, out_buffer.as_mut_ptr(), 16);

        let asset_id = core::ptr::read_volatile((TACTICAL_RADIO_RX_REG + 4) as *const u32);
        Ok(asset_id)
    }
}

/// Commands the NSA Type 1 hardware cryptographic chip to evaluate authentication tags in silicon
pub fn decrypt_and_authenticate_payload(
    raw_payload: &[u8; 16],
    decrypted_out: &mut [u8; 16]
) -> Result<(), AvionicsError> {
    unsafe {
        // Drop ciphertext buffer straight into the hardware cryptographic input rails
        let crypto_in_ptr = TYPE_1_CRYPTO_BASE as *mut u8;
        core::ptr::copy_nonoverlapping(raw_payload.as_ptr(), crypto_in_ptr, 16);

        // Query the hardware status verification register
        let status = core::ptr::read_volatile((TYPE_1_CRYPTO_BASE + 0x40) as *const u32);
        if status != 0x0000_0001 {
            return Err(AvionicsError::CryptoVerificationFailed);
        }

        // Extract the verified cleartext payload matrix
        let crypto_out_ptr = (TYPE_1_CRYPTO_BASE + 0x10) as *const u8;
        core::ptr::copy_nonoverlapping(crypto_out_ptr, decrypted_out.as_mut_ptr(), 16);
        Ok(())
    }
}

/// Dispatched outbound raw data segments over physical RF transmission registers
pub fn write_tactical_bus(frame: &[u8]) {
    unsafe {
        let tx_ptr = TACTICAL_RADIO_TX_REG as *mut u8;
        core::ptr::copy_nonoverlapping(frame.as_ptr(), tx_ptr, frame.len());
    }
}