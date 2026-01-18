// Mozilla native messaging, native app stdio functions in rust.
// (A first rust project.)
// See https://thunderbird.topicbox.com/groups/addons/T12e58420e03e786b

use std::io::{Read, Write};

// Function to read a message and return the text string.
// Spec: Each message is serialized using JSON, UTF-8 encoded and is preceded with an unsigned 32-bit value containing the message length in native byte order.
// Note: Only handles a json string - not an object. No error checking.

// Function to read a message from the addon.
fn get_message() -> String {
    // Read 4-byte native-endian message length
    let mut message_length_bytes = [0; 4];
    let _ = std::io::stdin().read_exact(&mut message_length_bytes[..]);
    // If the addon is disabled it will not read anything, so return an empty string
    if message_length_bytes == [0; 4] {
        return String::from("");
    }
    let message_length = u32::from_ne_bytes(message_length_bytes);
    // read that number of bytes for the message
    let length = usize::try_from(message_length).unwrap();
    let mut message_bytes = vec![0; length];
    let _ = std::io::stdin().read_exact(&mut message_bytes).unwrap();
    let message_string = std::str::from_utf8(&message_bytes[..]).unwrap();
    let message = serde_json::from_str(&message_string).unwrap();
    message
}

// Function to send a message to the addon.
fn send_message(message: String) {
    let message_json: String = serde_json::to_string(&message).unwrap();
    let message_bytes: &[u8] = message_json.as_bytes();
    // Construct 4-byte message-length header
    let message_length: u32 = message_json.len().try_into().unwrap();
    let message_length_bytes: &[u8; 4] = &message_length.to_ne_bytes();
    let _ = std::io::stdout().write_all(message_length_bytes);
    let _ = std::io::stdout().flush();
    let _ = std::io::stdout().write_all(message_bytes);
    let _ = std::io::stdout().flush();
}

// start of program
fn main() {
    // send started message to addon
    let startup_message = String::from("External app starting");
    send_message(startup_message);

    loop {
        let input = get_message();

        // empty string should only happen if the addon has disconnected the channel
        if input == "" {
            eprintln!("Port closed? Closing down.");
            break;
        }
        
        // Process the message

    }
}
