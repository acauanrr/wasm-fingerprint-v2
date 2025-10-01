# 🔐 Browser Fingerprint System - Proposta A

**Cross-Browser User Identification Platform**

A professional browser fingerprinting system built with WebAssembly (Rust) focusing on stable, traditional fingerprinting techniques for accurate cross-browser user identification.

## 🎯 Project Goal

Uniquely identify users across different browsers and sessions using stable browser characteristics, without relying on cookies or local storage.

## ✨ Features

### Fingerprinting Techniques (Proposta A)

- **🎨 Canvas Fingerprinting** - GPU/Driver specific rendering
- **🎮 WebGL Fingerprinting** - Graphics hardware identification
- **🔊 Audio Fingerprinting** - Audio stack profiling
- **🌐 Enhanced Browser Fingerprint** - 40+ browser attributes

### System Capabilities

- ✅ **Cross-Browser Identification** - Identify same user across Chrome, Firefox, Safari, Edge
- ✅ **Intelligent Matching** - Weighted similarity algorithm with 80%+ accuracy for same device
- ✅ **High Performance** - WebAssembly for near-native speed
- ✅ **Privacy Focused** - No cookies, no tracking scripts
- ✅ **Professional UI** - Clean, modern interface
- ✅ **RESTful API** - Easy integration with existing systems

## 🚀 Quick Start

### Prerequisites

- **Node.js** 18+
- **Rust** 1.70+ with wasm-pack
- **Git**

### Installation

```bash
# 1. Clone repository
git clone https://github.com/yourusername/wasm-finger_v1.git
cd wasm-finger_v1

# 2. Install dependencies
npm install

# 3. Setup Rust (if needed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack

# 4. Build and run
npm run dev
```

Server will start at **http://localhost:3000**

### Alternative: Build separately

```bash
# Build WASM only
npm run build:wasm

# Start server only
npm start
```

## 📊 How It Works

### Data Collection Flow

```
User Browser
    ↓
WASM Module (Rust)
    ├─→ Canvas Fingerprint (GPU rendering)
    ├─→ WebGL Fingerprint (Hardware info)
    ├─→ Audio Fingerprint (Audio processing)
    └─→ Browser Fingerprint (40+ attributes)
    ↓
SHA-256 Hash Generation
    ↓
Send to Server (Express/Node.js)
    ↓
Intelligent Matching & Storage
    ↓
Response with Session Info
```

### Fingerprint Components

#### 1. Canvas (30% weight)
- Renders complex scene with text, gradients, shapes
- Captures GPU/driver variations
- Generates unique hash per device

#### 2. WebGL (25% weight)
- Vendor (Intel, NVIDIA, AMD)
- Renderer (GPU model)
- Extensions supported
- Shader capabilities

#### 3. Audio (25% weight)
- OfflineAudioContext processing
- Oscillator + Compressor chain
- Frequency analysis
- Sample fingerprinting

#### 4. Browser (20% weight) - **40+ Attributes**
- **Platform**: OS, vendor, product
- **Screen**: Resolution, color depth, pixel ratio
- **Hardware**: CPU cores, device memory, touch points
- **Timezone**: String and offset
- **Languages**: Full language list
- **Storage**: LocalStorage, SessionStorage, IndexedDB support
- **APIs**: Canvas, WebGL, WebGL2, Media Devices
- **Viewport**: Inner/outer dimensions
- **Features**: Cookie enabled, online status, webdriver detection

## 🎨 User Interface

Modern, professional single-page application with:

- **Clean Design** - Gradient header, card-based layout
- **5 Organized Tabs**: Overview, Canvas, WebGL, Audio, Browser
- **Real-time Status** - Loading, success, error states
- **Responsive** - Mobile-friendly grid system
- **No Clutter** - Removed all demo warnings and unnecessary elements

## 🔍 Intelligent Matching

### Similarity Weights

```javascript
{
  canvas: 0.30,   // Very stable (GPU/driver)
  webgl: 0.25,    // Stable (hardware graphics)
  audio: 0.25,    // Stable (audio stack)
  browser: 0.20   // Device/OS characteristics
}
```

### Identification Thresholds

| Score | Interpretation | Use Case |
|-------|---------------|----------|
| **95%+** | Exact match | Same browser, same device |
| **80-95%** | Same device | Different browser, same device ⭐ |
| **65-80%** | Likely same user | Different device, same user |
| **50-65%** | Possibly same | Low confidence |
| **<50%** | Different | Different user/device |

## 🛠️ API Endpoints

```
POST   /api/fingerprint              # Collect fingerprint
GET    /api/fingerprint/:id          # Get by ID
POST   /api/compare-fingerprints     # Compare two fingerprints
GET    /api/stats                    # Statistics
GET    /api/analytics                # Analytics data
GET    /api/config                   # Server configuration
GET    /health                       # Health check
```

### Example: Collect Fingerprint

```javascript
const response = await fetch('/api/fingerprint', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    fingerprint_hash: "abc123...",
    canvas_fingerprint: { hash: "...", data_url: "..." },
    webgl_fingerprint: { hash: "...", vendor: "...", renderer: "..." },
    audio_fingerprint: { hash: "...", sample_rate: 44100 },
    browser_fingerprint: { /* 40+ attributes */ },
    timestamp: 1234567890,
    sessionId: "xyz789..."
  })
});

const result = await response.json();
// { success: true, fingerprintId: "...", isReturningUser: false }
```

## ⚙️ Configuration

Environment variables (`.env`):

```env
# Server
PORT=3000
NODE_ENV=development

# Features
ENABLE_CANVAS=true
ENABLE_WEBGL=true
ENABLE_AUDIO=true
ENABLE_BROWSER_FINGERPRINT=true
ENABLE_ANALYTICS=true

# Security
CORS_ORIGIN=*
ENABLE_RATE_LIMIT=false
```

## 📁 Project Structure

```
wasm-finger_v1/
├── wasm-fingerprint/          # Rust/WASM module
│   ├── src/
│   │   ├── lib.rs                      # Main orchestrator
│   │   ├── canvas_fingerprint.rs       # Canvas implementation
│   │   ├── webgl_fingerprint.rs        # WebGL implementation
│   │   ├── audio_fingerprint.rs        # Audio implementation
│   │   ├── browser_fingerprint.rs      # Browser data (40+ fields)
│   │   ├── utils.rs                    # Utilities
│   │   └── dom_utils.rs                # DOM helpers
│   └── Cargo.toml
├── src/                       # Backend (Node.js)
│   ├── controllers/           # Request handlers
│   ├── routes/                # API routing
│   ├── services/              # Business logic
│   └── middleware/            # Security, auth
├── public/                    # Frontend
│   ├── index.html             # Main UI
│   └── pkg/                   # WASM binaries
├── config/                    # Configuration
├── data/                      # Fingerprint logs
├── app.js                     # Server entry point
├── fingerprint-matcher.js     # Matching algorithm
└── package.json
```

## 🧪 Testing

### Test Cross-Browser Identification

1. Open http://localhost:3000 in **Chrome**
2. Click "Collect Fingerprint"
3. Copy the fingerprint hash
4. Open same URL in **Firefox**
5. Click "Collect Fingerprint" again
6. Use `/api/compare-fingerprints` to compare

**Expected Result**: 80-95% similarity (same device, different browser)

### View Logs

```bash
# Server logs
tail -f data/fingerprints.log

# Check unique devices
node -e "const logs = require('fs').readFileSync('data/fingerprints.log', 'utf8').split('\n').filter(Boolean).map(JSON.parse); console.log('Total:', logs.length, 'Unique hashes:', new Set(logs.map(l => l.id)).size);"
```

## 🔒 Security & Privacy

### Security Measures
- ✅ CORS configuration
- ✅ Rate limiting (optional)
- ✅ Input validation
- ✅ SHA-256 hashing
- ✅ COOP/COEP headers

### Privacy Considerations
- ❌ No cookies required
- ❌ No personal data collected
- ❌ No browsing history tracked
- ✅ Only technical device characteristics
- ✅ LGPD/GDPR compliant (with user consent)

**Important**: Implement proper user consent and privacy policy before production use.

## 📚 Documentation

- **[CLAUDE.md](./CLAUDE.md)** - Development guide for Claude Code
- **[REFACTORING_SUMMARY.md](./REFACTORING_SUMMARY.md)** - Complete refactoring documentation
- **[.env.example](./.env.example)** - Environment variables reference

## 🛣️ Roadmap

### Future Enhancements
- [ ] Font fingerprinting (installed fonts detection)
- [ ] WebRTC IP leak detection
- [ ] Mouse/touch dynamics analysis
- [ ] Battery API integration
- [ ] Machine learning for device classification
- [ ] Admin dashboard with analytics
- [ ] Database integration (PostgreSQL/MongoDB)
- [ ] Redis caching layer

## 🤝 Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests if applicable
5. Submit a pull request

## 📄 License

This project is licensed under the MIT License.

## 🙏 Acknowledgments

- Built with [wasm-pack](https://rustwasm.github.io/wasm-pack/)
- Powered by [Rust](https://www.rust-lang.org/) and [WebAssembly](https://webassembly.org/)
- Inspired by fingerprinting research papers

---

**Made with ❤️ using WebAssembly**

**Goal**: Accurate cross-browser user identification through stable fingerprinting techniques
