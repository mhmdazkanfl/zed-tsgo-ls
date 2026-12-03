"use strict";

// Keep the original URI if decoding would change path boundaries or fail to preserve the path.
function normalizeFileUri(uri, platform) {
    const match = /^file:\/\/([^/?#]*)(\/[^?#]*)$/.exec(uri);
    if (!match) {
        return uri;
    }
    const [, authority, pathname] = match;
    try {
        const segments = pathname.split("/").map(decodeURIComponent);
        if (segments.some((segment) => segment.includes("/") || segment.includes("\0")
            || (platform === "win32" && segment.includes("\\")))) {
            return uri;
        }
        if (authority === "") {
            if (/^[a-z]:/i.test(segments[1])) {
                segments[1] = segments[1][0].toLowerCase() + segments[1].slice(1);
            } else if (segments[1] === "" && segments[2]) {
                if (!segments[3] || !/^[a-z0-9._-]+$/i.test(segments[2])) {
                    return uri;
                }
                // TypeScript spells UNC paths as file://server/share.
                segments.splice(0, 2);
            }
        }
        // TypeScript escapes all characters outside the URI unreserved set in each path segment.
        const escaped = segments.map((segment) => encodeURIComponent(segment).replace(
            /[!'()*]/g, (character) => "%" + character.charCodeAt(0).toString(16).toUpperCase(),
        ));
        return `file://${authority}${escaped.join("/")}`;
    } catch {
        return uri;
    }
}

function normalizeHighlightRequest(message, platform = process.platform) {
    const uri = message?.params?.textDocument?.uri;
    if (message?.method !== "textDocument/documentHighlight" || typeof uri !== "string") {
        return;
    }
    const normalized = normalizeFileUri(uri, platform);
    if (normalized !== uri) {
        return {
            ...message,
            params: { ...message.params, textDocument: { ...message.params.textDocument, uri: normalized } },
        };
    }
}

module.exports = { normalizeHighlightRequest };
