# Pin stand-in

- new starts with the requested pin list and no open projects → tests/pins.rs::holds
- Successful opens acquire holds and failures record only the attempt → tests/pins.rs::holds
- A logged message is retained verbatim → tests/pins.rs::holds
