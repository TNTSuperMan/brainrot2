import { sleep, spawn } from "bun";
import { optimizeNextInvocation } from "bun:jsc";

const BF_MIN = 75;
const BF_MAX = 500;
const TIMEOUT_MS = 200;

function randomBF(): string {
    let code = "";
    let lv = 0;

    while (true) {
        if (code.length > BF_MAX) {
            code += "]".repeat(lv);
            return code;
        }
        switch (Math.floor(Math.random() * 7)) {
            case 0: code += "+"; break;
            case 1: code += "-"; break;
            case 2: code += "<"; break;
            case 3: code += ">"; break;
            case 4: code += "["; lv += 1; break;
            case 5:
                if (lv === 0) {
                    if (code.length > BF_MIN) {
                        return code;
                    } else {
                        continue;
                    }
                }
                lv -= 1;
                code += "]";
                break;
            case 6: code += "."; break;
        }
    }
}

optimizeNextInvocation(randomBF);

while (true) {
    const bf = randomBF();
    const proc = spawn({
        cmd: ["target/release/brainrot2", "run_fuzz", "_"],
        stdin: new Blob([bf]),
        stdout: "ignore",
        stderr: "pipe",
    });
    switch (await Promise.race([proc.exited, sleep(TIMEOUT_MS)])) {
        case undefined: // timeout
            proc.kill();
            await Bun.stdout.write("_");
            break;
        case 0: // success
        case 1: // error (SyntaxError/Safe OOB/TryFromInt)
            await Bun.stdout.write(".");
            break;
        case 101: // panic!!!
        default: // unknown, abort?
            const err = await proc.stderr.text();
            console.error(err);
            process.exit();
    }
}
