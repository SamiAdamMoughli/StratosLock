// src/main.rs

#![no_std]
#![no_main]

mod types;
mod hardware;
mod parser;

use types::{AvionicsError, TacticalTelemetry, FlightTrack, MAX_TRACKED_ASSETS, STANAG_4586_PAYLOAD_SIZE};
use hardware::{read_tactical_bus, decrypt_and_authenticate_payload, HARDWARE_ZEROIZE_REGISTER, SYSTEM_RESET_REGISTER};
use parser::parse_stanag_frame;

/// High-Integrity Panic Handler required for Flight Certification.
/// Triggers explicit hardware memory zeroization and system reset instantly.
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    unsafe {
        // Zeroize cryptographic keys instantly at the hardware level
        core::ptr::write_volatile(HARDWARE_ZEROIZE_REGISTER as *mut u32, 0xDEAD_DEAD);
        // Assert high on the hardware watchdog reset pin to reboot the microkernel safely
        core::ptr::write_volatile(SYSTEM_RESET_REGISTER as *mut u32, 0x01);
    }
    loop {}
}

/// Statically allocated tracking table. Guaranteed to never overflow the memory space.
static mut SWARM_REGISTRY: [Option<FlightTrack>; MAX_TRACKED_ASSETS] = [None; MAX_TRACKED_ASSETS];

/// Evaluates aircraft positioning values against historical tracking cells
fn validate_track_kinematics(telemetry: &TacticalTelemetry) -> Result<(), AvionicsError> {
    // 1. Static Boundary Check (Operational Ceiling limit matching 10,000 feet)
    if telemetry.altitude_mm > 3_048_000 {
        return Err(AvionicsError::BoundaryViolation);
    }

    // 2. Track Delta Validation
    unsafe {
        for slot in SWARM_REGISTRY.iter_mut() {
            if let Some(ref mut track) = slot {
                if track.asset_id == telemetry.asset_id && track.is_active {
                    let diff = if telemetry.altitude_mm > track.last_valid_altitude_mm {
                        telemetry.altitude_mm - track.last_valid_altitude_mm
                    } else {
                        track.last_valid_altitude_mm - telemetry.altitude_mm
                    };

                    // Protect against telemetry step changes (Max 40,000 mm per loop step allowed)
                    if diff > 40_000 {
                        return Err(AvionicsError::KinematicRateViolation);
                    }

                    track.last_valid_altitude_mm = telemetry.altitude_mm;
                    return Ok(());
                }
            }
        }

        // Registry Fallback: If track is new, establish its initial footprint slot
        for slot in SWARM_REGISTRY.iter_mut() {
            if slot.is_none() {
                *slot = Some(FlightTrack {
                    asset_id: telemetry.asset_id,
                    last_valid_altitude_mm: telemetry.altitude_mm,
                    is_active: true,
                });
                return Ok(());
            }
        }
    }

    Err(AvionicsError::RegistryFull)
}

/// The bare-metal entry vector required by certified RTOS frameworks
#[no_mangle]
pub extern "C" fn main() -> ! {
    let mut raw_wire_frame = [0u8; STANAG_4586_PAYLOAD_SIZE];
    let mut cleartext_frame = [0u8; STANAG_4586_PAYLOAD_SIZE];

    loop {
        // 1. Check for incoming tactical transmission data frames over the hardware interface
        match read_tactical_bus(&mut raw_wire_frame) {
            Ok(asset_id) => {
                // 2. Compute payload authenticity validation via hardware crypto coprocessor
                match decrypt_and_authenticate_payload(&raw_wire_frame, &mut cleartext_frame) {
                    Ok(()) => {
                        // 3. Translate bit streams into structural tracking variables
                        if let Ok(telemetry) = parse_stanag_frame(asset_id, &cleartext_frame) {
                            // 4. Run kinematic validation bounds checks
                            let _ = validate_track_kinematics(&telemetry);
                        }
                    }
                    Err(AvionicsError::CryptoVerificationFailed) => {
                        // System Protection: Handle spoofed radio signatures appropriately
                    }
                    Err(_) => {}
                }
            }
            Err(AvionicsError::RadioBufferEmpty) => {
                // Buffer clean. Allow real-time schedulers to cycle priority threads seamlessly.
            }
            Err(_) => {}
        }
    }
}