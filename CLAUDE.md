# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Browser Fingerprinting System focused on **Proposta A: Traditional Fingerprinting**

This system collects stable browser characteristics to uniquely identify users across different browsers and sessions:
- Canvas Fingerprinting (GPU/Driver specific)
- WebGL Fingerprinting (Hardware graphics)
- Audio Fingerprinting (Audio stack)
- Enhanced Browser Fingerprint (40+ attributes)

**Goal**: Cross-browser user identification

## Commands

### Build the WebAssembly module
```bash
npm run build:wasm
```

### Run the server
```bash
npm start
```

### Full build and run
```bash
npm run dev
```

## Architecture

### Core Components

**wasm-fingerprint/** - Rust/WebAssembly module
- `lib.rs` - Main orchestrator and data structures
- `canvas_fingerprint.rs` - Canvas rendering fingerprint
- `webgl_fingerprint.rs` - WebGL hardware fingerprint
- `audio_fingerprint.rs` - Audio processing fingerprint
- `browser_fingerprint.rs` - Enhanced browser attributes (40+ fields)
- `utils.rs` - Utility functions
- `dom_utils.rs` - DOM helpers

**Backend (Node.js/Express)**:
- `app.js` - Main server entry point
- `config/index.js` - Centralized configuration
- `src/controllers/` - Request handlers
- `src/routes/` - API routing
- `src/services/` - Business logic (log, fingerprint matching)
- `src/middleware/` - Security and authentication
- `fingerprint-matcher.js` - Intelligent similarity matching

**Frontend**:
- `public/index.html` - Single-page application
- `public/pkg/` - Compiled WASM binaries

### Key Technical Decisions

- **WebAssembly** for performance and detection evasion
- **Rust** for memory safety and low-level operations
- **SHA-256 hashing** for fingerprint generation
- **Weighted similarity matching** for cross-browser identification
- **Traditional APIs only** (no hardware benchmarking)

## Data Flow

1. Frontend loads WASM module
2. User clicks "Collect Fingerprint"
3. WASM collects: Canvas + WebGL + Audio + Browser data
4. Generates composite SHA-256 hash
5. Sends to server via `/api/fingerprint`
6. Server logs data and responds with session info
7. Frontend displays results in organized tabs

## Browser Fingerprint Attributes (40+)

The system collects comprehensive browser information:
- **Platform & OS**: Platform, vendor, product, app info
- **Screen**: Resolution, color depth, pixel ratio, available size
- **Hardware**: Concurrency cores, device memory, touch points
- **Timezone**: String and offset
- **Languages**: Primary language and full list
- **Storage**: localStorage, sessionStorage, indexedDB support
- **APIs**: Canvas, WebGL/2, Media Devices support
- **Viewport**: Inner/outer dimensions
- **Features**: Cookie enabled, online status, webdriver detection

## Fingerprint Matching

The `FingerprintMatcher` uses weighted comparison:

**Weights** (optimized for cross-browser):
```javascript
{
  canvas: 0.30,   // Very stable (GPU/driver)
  webgl: 0.25,    // Stable (hardware graphics)
  audio: 0.25,    // Stable (audio stack)
  browser: 0.20   // Important device/OS characteristics
}
```

**Thresholds**:
- 95%+ = Exact match (same browser, same device)
- 80%+ = Same device (possibly different browser) ⭐
- 65-80% = Likely same user
- 50-65% = Possibly same user
- <50% = Different user/device

## Common Tasks

### Adding new browser attributes
1. Update `BrowserFingerprint` struct in `browser_fingerprint.rs`
2. Collect data in `BrowserFingerprint::collect()`
3. Rebuild WASM: `npm run build:wasm`
4. Frontend will automatically display new fields

### Testing fingerprint collection
1. `npm run dev`
2. Open http://localhost:3000
3. Click "Collect Fingerprint"
4. Check browser console for detailed logs
5. Verify data in server logs

### Testing cross-browser identification
1. Collect fingerprint in Chrome
2. Collect fingerprint in Firefox (same device)
3. Use `/api/compare-fingerprints` endpoint
4. Should get 80%+ similarity score

## File Structure (Clean)

```
wasm-finger_v1/
├── wasm-fingerprint/          # Rust/WASM module
│   ├── src/
│   │   ├── lib.rs            # Main
│   │   ├── canvas_fingerprint.rs
│   │   ├── webgl_fingerprint.rs
│   │   ├── audio_fingerprint.rs
│   │   ├── browser_fingerprint.rs
│   │   ├── utils.rs
│   │   └── dom_utils.rs
│   └── Cargo.toml
├── src/                       # Backend
│   ├── controllers/
│   ├── routes/
│   ├── services/
│   └── middleware/
├── public/                    # Frontend
│   ├── index.html            # Main UI
│   └── pkg/                  # WASM binaries
├── config/                    # Configuration
│   └── index.js
├── data/                      # Fingerprint logs
├── app.js                     # Server entry
├── fingerprint-matcher.js     # Matching logic
├── package.json
└── REFACTORING_SUMMARY.md     # Full refactoring docs
```

## Important Notes

- **No hardware benchmarking** (removed in refactoring)
- **Focus on stable characteristics** for cross-browser matching
- **WebGL handles missing extensions gracefully**
- **Audio uses OfflineAudioContext** for consistency
- **Canvas uses complex unicode scenes** for uniqueness
- **Browser fingerprint auto-formats** arrays, booleans, nulls

## API Endpoints

```
POST   /api/fingerprint              # Collect fingerprint
GET    /api/fingerprint/:id          # Get by ID
POST   /api/compare-fingerprints     # Compare two fingerprints
GET    /api/stats                    # Statistics
GET    /api/analytics                # Analytics data
GET    /api/config                   # Server config
GET    /health                       # Health check
```

## Environment Variables

See `.env.example` for all configuration options.

Key variables:
- `ENABLE_CANVAS=true`
- `ENABLE_WEBGL=true`
- `ENABLE_AUDIO=true`
- `ENABLE_BROWSER_FINGERPRINT=true`
- `ENABLE_ANALYTICS=true`
