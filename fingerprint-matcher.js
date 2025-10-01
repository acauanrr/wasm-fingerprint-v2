/**
 * Fingerprint Matching System - Proposta A (Traditional Fingerprinting)
 *
 * This module implements intelligent fingerprint matching focused on
 * stable browser characteristics: Canvas, WebGL, Audio, and Browser Info.
 * Goal: Identify the same user across different browsers on the same or different devices.
 */

class FingerprintMatcher {
    constructor() {
        // Component weights - optimized for cross-browser user identification
        this.weights = {
            canvas: 0.30,        // Very stable, unique per GPU/driver
            webgl: 0.25,         // Stable, identifies hardware graphics
            audio: 0.25,         // Stable, identifies audio stack
            browser: 0.20        // Important for device/OS characteristics
        };

        // Similarity thresholds
        this.thresholds = {
            exact_match: 0.95,     // 95%+ = exact match (same browser, same device)
            same_device: 0.80,     // 80%+ = same device (possibly different browser)
            likely_same: 0.65,     // 65-80% = likely same user
            possibly_same: 0.50,   // 50-65% = possibly same user
            different: 0.0         // < 50% = different user/device
        };
    }

    /**
     * Calculate similarity between two fingerprints
     * Returns a score between 0 and 1
     */
    calculateSimilarity(fp1, fp2) {
        if (!fp1 || !fp2) return 0;

        let totalScore = 0;
        let totalWeight = 0;

        // Canvas fingerprint comparison (exact match or not)
        if (fp1.canvas_fingerprint && fp2.canvas_fingerprint) {
            const canvasMatch = fp1.canvas_fingerprint.hash === fp2.canvas_fingerprint.hash ? 1 : 0;
            totalScore += canvasMatch * this.weights.canvas;
            totalWeight += this.weights.canvas;
        }

        // WebGL comparison
        if (fp1.webgl_fingerprint && fp2.webgl_fingerprint) {
            const webglScore = this.compareWebGL(fp1.webgl_fingerprint, fp2.webgl_fingerprint);
            totalScore += webglScore * this.weights.webgl;
            totalWeight += this.weights.webgl;
        }

        // Audio comparison
        if (fp1.audio_fingerprint && fp2.audio_fingerprint) {
            const audioMatch = fp1.audio_fingerprint.hash === fp2.audio_fingerprint.hash ? 1 : 0;
            totalScore += audioMatch * this.weights.audio;
            totalWeight += this.weights.audio;
        }

        // Browser fingerprint comparison (new enhanced structure)
        const browserField = fp1.browser_fingerprint || fp1.browser_info;
        const browserField2 = fp2.browser_fingerprint || fp2.browser_info;

        if (browserField && browserField2) {
            const browserScore = this.compareBrowserFingerprint(browserField, browserField2);
            totalScore += browserScore * this.weights.browser;
            totalWeight += this.weights.browser;
        }

        // Normalize score
        return totalWeight > 0 ? totalScore / totalWeight : 0;
    }

    /**
     * Compare WebGL fingerprints
     */
    compareWebGL(webgl1, webgl2) {
        let score = 0;
        let components = 0;

        // Vendor match (very stable per GPU)
        if (webgl1.vendor === webgl2.vendor) {
            score += 0.5;
        }
        components += 0.5;

        // Renderer match (stable per GPU model)
        if (webgl1.renderer === webgl2.renderer) {
            score += 0.4;
        }
        components += 0.4;

        // Hash match (complete WebGL fingerprint)
        if (webgl1.hash === webgl2.hash) {
            score += 0.1;
        }
        components += 0.1;

        return score / components;
    }

    /**
     * Compare browser fingerprints (enhanced version with more fields)
     * Focus on hardware and OS characteristics that persist across browsers
     */
    compareBrowserFingerprint(browser1, browser2) {
        let matches = 0;
        let total = 0;

        // Platform - highly important (same OS)
        if (browser1.platform === browser2.platform) matches += 3;
        total += 3;

        // Screen resolution - very stable per device
        if (browser1.screen_resolution === browser2.screen_resolution) matches += 2.5;
        total += 2.5;

        // Screen dimensions (alternative)
        if (browser1.screen_width === browser2.screen_width &&
            browser1.screen_height === browser2.screen_height) matches += 2;
        total += 2;

        // Available screen size
        if (browser1.screen_avail_width === browser2.screen_avail_width &&
            browser1.screen_avail_height === browser2.screen_avail_height) matches += 1.5;
        total += 1.5;

        // Color depth - stable per device
        if (browser1.screen_color_depth === browser2.screen_color_depth) matches += 1;
        total += 1;

        // Pixel depth
        if (browser1.screen_pixel_depth === browser2.screen_pixel_depth) matches += 1;
        total += 1;

        // Pixel ratio - important for device identification
        if (browser1.pixel_ratio && browser2.pixel_ratio &&
            Math.abs(browser1.pixel_ratio - browser2.pixel_ratio) < 0.1) matches += 1.5;
        total += 1.5;

        // Hardware concurrency - very stable per device
        if (browser1.hardware_concurrency === browser2.hardware_concurrency) matches += 2;
        total += 2;

        // Max touch points - stable per device type
        if (browser1.max_touch_points === browser2.max_touch_points) matches += 1;
        total += 1;

        // Timezone - stable per user location
        if (browser1.timezone_offset === browser2.timezone_offset) matches += 1;
        total += 1;

        // Timezone string
        if (browser1.timezone === browser2.timezone) matches += 1;
        total += 1;

        // Language - somewhat stable per user
        if (browser1.language === browser2.language) matches += 0.5;
        total += 0.5;

        // Languages array similarity
        if (browser1.languages && browser2.languages) {
            const langSimilarity = this.compareArrays(browser1.languages, browser2.languages);
            matches += langSimilarity * 0.5;
        }
        total += 0.5;

        // User agent family - reduced weight for cross-browser matching
        const ua1Family = this.getUserAgentFamily(browser1.user_agent);
        const ua2Family = this.getUserAgentFamily(browser2.user_agent);
        if (ua1Family === ua2Family) matches += 0.3; // Low weight to allow cross-browser matching
        total += 0.3;

        // Canvas/WebGL support
        if (browser1.canvas_support === browser2.canvas_support) matches += 0.5;
        total += 0.5;

        if (browser1.webgl_support === browser2.webgl_support) matches += 0.5;
        total += 0.5;

        if (browser1.webgl2_support === browser2.webgl2_support) matches += 0.5;
        total += 0.5;

        // Storage support
        if (browser1.local_storage === browser2.local_storage) matches += 0.3;
        total += 0.3;

        if (browser1.indexed_db === browser2.indexed_db) matches += 0.3;
        total += 0.3;

        // Cookie enabled
        if (browser1.cookie_enabled === browser2.cookie_enabled) matches += 0.3;
        total += 0.3;

        return total > 0 ? matches / total : 0;
    }

    /**
     * Compare two arrays for similarity
     */
    compareArrays(arr1, arr2) {
        if (!arr1 || !arr2) return 0;
        if (arr1.length === 0 && arr2.length === 0) return 1;

        const set1 = new Set(arr1);
        const set2 = new Set(arr2);

        let intersection = 0;
        for (const item of set1) {
            if (set2.has(item)) intersection++;
        }

        const union = new Set([...set1, ...set2]).size;
        return union > 0 ? intersection / union : 0;
    }

    /**
     * Extract browser family from user agent
     */
    getUserAgentFamily(userAgent) {
        if (!userAgent) return 'unknown';

        if (userAgent.includes('Chrome') && !userAgent.includes('Edg')) return 'Chrome';
        if (userAgent.includes('Firefox')) return 'Firefox';
        if (userAgent.includes('Safari') && !userAgent.includes('Chrome')) return 'Safari';
        if (userAgent.includes('Edg')) return 'Edge';
        if (userAgent.includes('Opera') || userAgent.includes('OPR')) return 'Opera';

        return 'other';
    }

    /**
     * Determine if two fingerprints are from the same device/user
     */
    isSameDevice(fp1, fp2) {
        const similarity = this.calculateSimilarity(fp1, fp2);
        return similarity >= this.thresholds.same_device;
    }

    /**
     * Get match confidence level
     */
    getMatchConfidence(similarity) {
        if (similarity >= this.thresholds.exact_match) return 'exact';
        if (similarity >= this.thresholds.same_device) return 'high';
        if (similarity >= this.thresholds.likely_same) return 'medium';
        if (similarity >= this.thresholds.possibly_same) return 'low';
        return 'none';
    }

    /**
     * Group fingerprints by user/device
     * Returns array of user groups
     */
    groupFingerprintsByDevice(fingerprints) {
        const groups = [];

        for (const fp of fingerprints) {
            let foundGroup = false;

            // Try to find an existing group for this fingerprint
            for (const group of groups) {
                // Compare with the first fingerprint in the group
                const similarity = this.calculateSimilarity(
                    fp.data || fp,
                    group.fingerprints[0].data || group.fingerprints[0]
                );

                if (similarity >= this.thresholds.same_device) {
                    group.fingerprints.push(fp);
                    group.sessions.add(fp.sessionId);
                    foundGroup = true;
                    break;
                }
            }

            // Create new group if no match found
            if (!foundGroup) {
                groups.push({
                    userId: `user_${groups.length + 1}`,
                    fingerprints: [fp],
                    sessions: new Set([fp.sessionId])
                });
            }
        }

        return groups;
    }

    /**
     * Calculate statistics based on fingerprint similarity
     */
    calculateStatistics(logs) {
        if (!logs || logs.length === 0) {
            return {
                totalFingerprints: 0,
                uniqueDevices: 0,
                returningDevices: 0,
                averageCollectionsPerDevice: 0,
                deviceGroups: []
            };
        }

        // Group fingerprints by user/device
        const userGroups = this.groupFingerprintsByDevice(logs);

        // Calculate statistics
        const uniqueDevices = userGroups.length;
        const returningDevices = userGroups.filter(g => g.fingerprints.length > 1).length;
        const totalFingerprints = logs.length;
        const averageCollectionsPerDevice = uniqueDevices > 0
            ? (totalFingerprints / uniqueDevices).toFixed(2)
            : 0;

        return {
            totalFingerprints,
            uniqueDevices,
            returningDevices,
            averageCollectionsPerDevice,
            deviceGroups: userGroups.map(g => ({
                userId: g.userId,
                fingerprintCount: g.fingerprints.length,
                sessionCount: g.sessions.size,
                firstSeen: g.fingerprints[0].serverTimestamp,
                lastSeen: g.fingerprints[g.fingerprints.length - 1].serverTimestamp
            }))
        };
    }
}

module.exports = FingerprintMatcher;
