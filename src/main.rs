use chrono::Utc;
use nmea::Nmea;
use std::thread::sleep;
use std::time::Duration;

#[derive(Debug, PartialEq)]
enum TrackerState {
    NormalSleep,
    ActiveEmergency,
    CriticalLowPower,
}

struct SystemStatus {
    battery_percentage: u8,
    state: TrackerState,
    is_sos_triggered: bool,
}
fn main() {
    println!("--- Starting Rust Safety Tracker Simulation ---");

    let mut hardware = SystemStatus {
        battery_percentage: 100,
        state: TrackerState::NormalSleep,
        is_sos_triggered: false,
    };

    // right now we are just simulating the GPS data input, in a real application this would come from a GPS module
    let raw_gps_data: &str = "$GPGGA,123519,4807.038,N,01131.000,E,1,08,0.9,545.4,M,46.9,M,,*47";

    // loop simiularion
    for second in 0..=5 {
        println!("\n[Second {}] Checking system sensors...", second);

        if second == 3 {
            println!("⚠️ EMERGENCY: SOS button pressed by user!");
            hardware.is_sos_triggered = true;
        }

        hardware.battery_percentage -= 5;

        if hardware.is_sos_triggered {
            hardware.state = TrackerState::ActiveEmergency;
        } else if hardware.battery_percentage < 20 {
            hardware.state = TrackerState::CriticalLowPower;
        } else {
            hardware.state = TrackerState::NormalSleep;
        }
        // execute behaviour based on current state
        match hardware.state {
            TrackerState::NormalSleep => {
                println!("🔋 State: Normal. Battery: {}%", hardware.battery_percentage);
                println!("💤 MCU entering deep sleep. Waking up in 10 minutes to save power...");
            }
            TrackerState::ActiveEmergency => {
                println!("🚨 State: ACTIVE EMERGENCY. Battery: {}%", hardware.battery_percentage);
                let mut nmea_parser = Nmea::default();
                if nmea_parser.parse(raw_gps_data).is_ok() {
                    let lat = nmea_parser.latitude().unwrap_or(0.0);
                    let lon = nmea_parser.longitude().unwrap_or(0.0);

                    println!("🛰️ GPS Lock Acquired successfully!");
                    println!("📍 Coordinates: Latitude: {:.6}, Longitude: {:.6}", lat, lon);
                    println!(
                        "🔗 Task Force Google Maps Link: https://google.com{:.6},{:.6}",
                        lat,
                        lon
                    );
                } else {
                    println!(
                        "📡 GPS Signal Lost in dense bush. Falling back to LBS Cell-Tower tracking..."
                    );
                }
                capture_and_compress_photo();
            }
            // send a message to their phone using their email so they can plug it unless in an emergency we skip this behaviour not to alert the ops
            TrackerState::CriticalLowPower => {
                println!("🪫 State: CRITICAL LOW POWER!");
                println!(
                    "🔌 Shutting off GPS and Cellular. Broadcasting local Bluetooth beacon only!"
                );
            }
        }

        sleep(Duration::from_secs(2)); // Pause for 2 seconds to make the terminal output readable
    }
}

// 3. Simulates taking a small photo and optimizing it for weak Nigerian 2G networks
fn capture_and_compress_photo() {
    println!("📸 Camera: Emergency triggered. Capturing frame...");

    // In a real device, this would pull raw pixels from an OV2640 lens
    let simulated_raw_photo_size_kb = 1200;
    println!("💾 Raw photo size: {} KB", simulated_raw_photo_size_kb);

    // Rust memory-safe compression algorithm simulation
    let compressed_photo_size_kb = 15;
    let timestamp = Utc::now().format("%Y-%M-%d %H:%M:%S").to_string();

    println!("⚡ Rust compressed the photo by 98% down to just {} KB!", compressed_photo_size_kb);
    println!(
        "📤 Packet Ready: Sending [Photo ({}KB) + Timestamp ({})] via 2G SMS/UDP pipeline...",
        compressed_photo_size_kb,
        timestamp
    );
}

// when building for real we'll use sockets for real time update,
// leverage tokio and async rust for multithreadedness,
// talk to the cpu to get the battery percentage,
// link the user to an active email and a associate email that's not theirs for quick prompts and updates
// talk to the solar panel to see condition and if it's needed to be change
// calculate damage done to the device so users know when to replace
// link with the taskforce so they can be unguard
// use a time series database and others
// and for me disappear a bit since we can't trust anyone
