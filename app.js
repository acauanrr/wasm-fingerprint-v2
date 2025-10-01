const express = require('express');
const cors = require('cors');
const bodyParser = require('body-parser');
const cookieParser = require('cookie-parser');
const config = require('./config');
const routes = require('./src/routes');
const { securityHeaders, createRateLimiter } = require('./src/middleware/security.middleware');

const app = express();
const PORT = config.server.port;

app.use(securityHeaders);

app.use(cookieParser());
app.use(cors(config.security.cors));
app.use(bodyParser.json({ limit: '10mb' }));

if (config.security.rateLimit.enabled) {
    app.use('/api/', createRateLimiter());
}

app.use(express.static('public'));
app.use('/wasm', express.static('wasm-fingerprint/pkg'));
app.use('/wasm-fingerprint', express.static('wasm-fingerprint'));

app.use('/', routes);

// In production (Heroku), don't specify host - let it bind to 0.0.0.0
const listenArgs = config.server.isProduction
    ? [PORT]
    : [PORT, config.server.host];

app.listen(...listenArgs, () => {
    console.log(`\n${'='.repeat(60)}`);
    console.log(`🚀 Fingerprint Server - Proposta A (Traditional)`);
    console.log(`${'='.repeat(60)}`);
    console.log(`Environment: ${config.server.nodeEnv}`);
    console.log(`Server: ${config.server.isProduction ? `Port ${PORT}` : `http://${config.server.host}:${PORT}`}`);
    console.log(`\n📋 Features Enabled (Proposta A):`);
    Object.entries(config.features).forEach(([feature, enabled]) => {
        const featureNames = {
            canvas: 'Canvas Fingerprinting',
            webgl: 'WebGL Fingerprinting',
            audio: 'Audio Fingerprinting',
            browserFingerprint: 'Browser Fingerprint (40+ attributes)',
            analytics: 'Analytics & Statistics'
        };
        const displayName = featureNames[feature] || feature;
        console.log(`  ${enabled ? '✅' : '❌'} ${displayName}`);
    });
    console.log(`\n🎯 Goal: Cross-browser user identification`);
    console.log(`${'='.repeat(60)}\n`);
});

module.exports = app;