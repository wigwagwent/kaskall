# 🐌 SnailCall

**The world's slowest premium network.**

Every byte takes exactly 2.5 seconds or so to reach exactly one other person. Encrypted end-to-end. Voice only.

*Because latency isn't a bug, it's a luxury.*

---

## What Is This?

SnailCall is the **first phone call application running over a PoW blockchain** (Kaspa). 

- 🔒 **End-to-end encrypted**: Your slow calls are your private slow calls.
- 🌍 **Global network**: International roaming at ~$0.003/min.
- 🎤 **Voice only**: No text. This is a phone, not a typewriter.
- 🎯 **Vibe coded**: Easier to find a bug than a working feature.

## Features

- ✅ Android support (with caveats)
- ✅ Desktop support
- ✅ Runs entirely on Kaspa blockchain
- ✅ ~2.5 second latency (ish)
- ⚠️ Android native keyboard is broken (upstream bug)
- ⚠️ Needs 60+ UTXOs or it crashes
- ⚠️ Many features are aspirational

## Screenshots

**Mobile App**

*Home screen*
![Home screen](screenshots/homescreen.png)

*Contacts list*
![Contaact List](screenshots/contacts.png)

*Active call*
![Active Call](screenshots/incall.png)

## Installation

### Desktop
```bash
cargo run --release
```

## Android Installation

### From Source

**Dependencies:**
- Android Studio
- `cargo-ndk`
- Probably a lot more

**Build:**
```bash
./build-android.sh
```

Have phone plugged in and pray. (Depends on above but is stable once working)

### Pre-built APK

Download from [Releases](../../releases)

## Technical Details

**Blockchain Layer**
- Runs on Kaspa (fast PoW blockchain)
- First voice call application over proof-of-work
- Requires minimum 60 UTXOs (keep topped up or crashes will occur)
- All data routed through on-chain transactions

**Pricing**
- ~$0.003 per minute
- Uses standard Kaspa transactions
- Can you call someone with a Visa card? Didn't think so.

## Known Issues

- Desktop: Works most of the time
- Android: Keyboard input broken (upstream issue)
- Both: Crashes if UTXO count drops below 60
- General: The bug list is longer than the feature list, but we shipped it anyway

## Why Does This Exist?

One-sentence pitch:
> *"Built a zero-interrupt, ultra-cheap, encrypted global network running voice calls over a PoW blockchain—first of its kind."*

## License

Licensed under either of Apache License, Version 2.0 or MIT license at your option.

---

*"Talk to me... in 2.5 seconds or so."*