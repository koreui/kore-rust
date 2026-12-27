import { createHmac } from 'node:crypto';

const ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
const PERIOD_SECONDS = 30;

function decodeBase32(secret: string) {
    const bits = Array.from(secret.replace(/[\s=]/g, '').toUpperCase())
        .map((character) => ALPHABET.indexOf(character).toString(2).padStart(5, '0'))
        .join('');

    return Buffer.from((bits.match(/.{8}/g) ?? []).map((byte) => parseInt(byte, 2)));
}

/** El código que mostraría la aplicación de autenticación (RFC 6238). */
export function totp(secret: string, periodsAhead = 0) {
    const counter = Buffer.alloc(8);
    counter.writeBigUInt64BE(BigInt(Math.floor(Date.now() / 1000 / PERIOD_SECONDS) + periodsAhead));

    const digest = createHmac('sha1', decodeBase32(secret)).update(counter).digest();
    const offset = digest.readUInt8(digest.length - 1) & 0xf;
    const number = (digest.readUInt32BE(offset) & 0x7fffffff) % 1_000_000;

    return String(number).padStart(6, '0');
}
