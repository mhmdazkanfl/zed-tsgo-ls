"use strict";

const { spawn } = require("node:child_process");
const { statSync } = require("node:fs");
const { dirname, resolve } = require("node:path");
const { pipeline } = require("node:stream/promises");

const headerTerminator = "\r\n\r\n";

function encodeFrame(message) {
    const body = Buffer.from(JSON.stringify(message));
    const header = Buffer.from(`Content-Length: ${body.length}${headerTerminator}`);
    return Buffer.concat([header, body]);
}

// LSP counts bytes. Keep the original header and body so unchanged frames can pass through.
async function* readFrames(input) {
    const empty = Buffer.alloc(0);
    let header = empty;
    let remaining = 0;
    let bodyParts = [];

    for await (const chunk of input) {
        let offset = 0;
        while (offset < chunk.length) {
            if (remaining === 0) {
                const next = chunk.subarray(offset);
                const data = header.length === 0 ? next : Buffer.concat([header, next]);
                const end = data.indexOf(headerTerminator);
                if (end === -1) {
                    header = data;
                    break;
                }
                const [field, duplicate] = data
                    .toString("ascii", 0, end)
                    .matchAll(/^Content-Length:([^\r\n]*)\r?$/gim);
                const length = /^[ \t]*(\d+)[ \t]*$/.exec(field?.[1] ?? "");
                remaining = Number(length?.[1]);
                if (duplicate || !Number.isSafeInteger(remaining) || remaining <= 0) {
                    throw new Error("Invalid LSP Content-Length");
                }
                offset += end + headerTerminator.length - header.length;
                header = data.subarray(0, end + headerTerminator.length);
            }

            const part = chunk.subarray(offset, offset + remaining);
            bodyParts.push(part);
            offset += part.length;
            remaining -= part.length;
            if (remaining > 0) {
                continue;
            }

            const body = bodyParts.length === 1 ? bodyParts[0] : Buffer.concat(bodyParts);
            yield { header, body };
            header = empty;
            bodyParts = [];
        }
    }

    if (header.length > 0) {
        throw new Error("Incomplete LSP message");
    }
}

async function* rewriteRequests(input, rewriteRequest) {
    for await (const { header, body } of readFrames(input)) {
        const message = JSON.parse(body.toString("utf8"));
        const replacement = rewriteRequest(message);
        yield replacement === undefined ? Buffer.concat([header, body]) : encodeFrame(replacement);
    }
}

function run(binary, args, cwd, rewriteRequest) {
    const server = spawn(binary, args, {
        cwd,
        stdio: ["pipe", "pipe", "inherit"],
        windowsHide: true,
    });
    let exited = false;
    let failed = false;

    function fail(error) {
        if (failed) {
            return;
        }
        failed = true;
        console.error(`TypeScript proxy: ${error.message}`);
        process.exitCode = 1;
        process.stdin.destroy();
        server.kill();
    }

    server.on("error", fail);
    server.once("exit", (code) => {
        exited = true;
        if (!failed) {
            process.exitCode = code ?? 1;
        }
        process.stdin.destroy();
    });
    pipeline(process.stdin, (input) => rewriteRequests(input, rewriteRequest), server.stdin).catch(
        (error) => {
            // A child can close stdin before it finishes writing or reports its exit status.
            if (!exited && error.code !== "EPIPE") {
                fail(error);
            }
        },
    );
    pipeline(server.stdout, process.stdout).catch(fail);
}

if (require.main === module) {
    const { normalizeHighlightRequest } = require("./highlight.cjs");
    const [binary, args, worktree] = JSON.parse(process.env.ZED_TSGO_PROXY_CONFIG);
    delete process.env.ZED_TSGO_PROXY_CONFIG;
    delete process.env.ZED_TSGO_PROXY_NODE;

    let cwd;
    if (worktree != null) {
        const stat = statSync(worktree, { throwIfNoEntry: false });
        cwd = stat?.isDirectory() ? worktree : dirname(worktree);
    }

    run(resolve(__dirname, binary), args, cwd, normalizeHighlightRequest);
}

module.exports = { rewriteRequests };
