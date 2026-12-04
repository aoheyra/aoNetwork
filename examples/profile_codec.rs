//! Deterministic workload for Valgrind and Callgrind profiling.

use ao_network::{BEACON_LEN, Beacon, BeaconFlags, Channel, Frame, HelloFrame};

const DEFAULT_ITERATIONS: usize = 100_000;
const ENV_ITERATIONS: &str = "AONETWORK_PROFILE_ITERATIONS";

fn iterations_from_env() -> Result<usize, String> {
    let Ok(value) = std::env::var(ENV_ITERATIONS) else {
        return Ok(DEFAULT_ITERATIONS);
    };

    let iterations = value
        .parse::<usize>()
        .map_err(|_| format!("{ENV_ITERATIONS} must be a positive integer"))?;
    if iterations == 0 {
        return Err(format!("{ENV_ITERATIONS} must be greater than zero"));
    }

    Ok(iterations)
}

fn main() -> Result<(), String> {
    let iterations = iterations_from_env()?;

    let hello = HelloFrame::new(1, 1, 0x0102_0304, 16 * 1024, [9; 16], vec![1, 2, 3, 4, 5])
        .map_err(|error| format!("profile fixture must be valid: {error}"))?;

    let beacon = Beacon {
        flags: BeaconFlags {
            accepting: true,
            relay_willing: true,
            low_battery: false,
        },
        degree: 3,
        max_links: 5,
        hint: [0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77],
        digest: [0xDE, 0xAD, 0xBE, 0xEF],
    };

    let payload = vec![0xA5; 1024];
    let mut checksum = 0_u64;

    for index in 0..iterations {
        let frame = if index % 2 == 0 {
            Frame::Hello(hello.clone())
        } else {
            Frame::Data {
                channel: Channel::Control,
                payload: payload.clone(),
            }
        };

        let encoded = frame
            .encode()
            .map_err(|error| format!("profile frame must encode: {error}"))?;
        let decoded = Frame::decode(&encoded)
            .map_err(|error| format!("profile frame must decode: {error}"))?;
        checksum = checksum.wrapping_add(match decoded {
            Frame::Hello(hello) => hello.app_hello.len() as u64,
            Frame::Data { payload, .. } => payload.len() as u64,
            Frame::Ping | Frame::Pong | Frame::Bye => 0,
            Frame::Credit { reserved } => reserved as u64,
        });

        let beacon_bytes = beacon.encode();
        let decoded_beacon = Beacon::decode(&beacon_bytes)
            .map_err(|error| format!("profile beacon must decode: {error}"))?;
        checksum = checksum
            .wrapping_add(beacon_bytes.len() as u64)
            .wrapping_add(decoded_beacon.degree as u64);

        let ping = Frame::Ping
            .encode()
            .map_err(|error| format!("ping must encode: {error}"))?;
        let ping_decoded =
            Frame::decode(&ping).map_err(|error| format!("ping must decode: {error}"))?;
        checksum = checksum.wrapping_add(match ping_decoded {
            Frame::Ping => 1,
            _ => 0,
        });
    }

    if beacon.encode().len() != BEACON_LEN {
        return Err("profile beacon length is incorrect".to_owned());
    }
    if checksum == u64::MAX {
        return Err("profile checksum was not stable".to_owned());
    }

    Ok(())
}
