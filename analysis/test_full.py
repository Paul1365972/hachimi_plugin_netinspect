#!/usr/bin/env python3
import json
import base64
import msgpack
from pathlib import Path
from typing import Any, Dict, List, Tuple, Callable
from dataclasses import dataclass
from cryptography.hazmat.primitives.ciphers import Cipher, algorithms, modes
from cryptography.hazmat.primitives import padding
import hashlib
import pprint

@dataclass
class NetworkData:
    id: int
    req_uncompressed: str
    req_compressed: str
    req_key: str
    req_iv: str
    res_uncompressed: str
    res_compressed: str
    res_key: str
    res_iv: str

    @classmethod
    def from_dict(cls, data: Dict[str, Any]) -> 'NetworkData':
        return cls(
            id=data['id'],
            req_uncompressed=data['req_uncompressed'],
            req_compressed=data['req_compressed'],
            req_key=data['req_key'],
            req_iv=data['req_iv'],
            res_uncompressed=data['res_uncompressed'],
            res_compressed=data['res_compressed'],
            res_key=data['res_key'],
            res_iv=data['res_iv']
        )

def load_json(file_path: Path) -> NetworkData:
    with open(file_path, 'r') as f:
        raw_data = json.load(f)
        return NetworkData.from_dict(raw_data)

def decode_base64(data: str) -> bytes:
    return base64.b64decode(data)

def decode_hex(data: str) -> bytes:
    return bytes.fromhex(data)

def try_find(data: bytes, callback: Callable[[bytes], Any], min_len: int = 3, filter: bool = False) -> List[Tuple[int, int, Any]]:
    results = []
    for start in range(0, len(data) - min_len):
        for end in range(start + min_len, len(data) + 1):
            try:
                sub = data[start:end]
                value = callback(sub)
                results.append((start, end, value))
            except:
                pass

    if filter:
        results = [(s, e, v) for s, e, v in results if not any(s2 <= s and e <= e2 and v != v2 for s2, e2, v2 in results)]

    return results

def analyze_msgpack(data: bytes) -> List[Tuple[int, int, Any]]:
    print(f"Msgpack Data has {len(data)} bytes")
    results = try_find(data, lambda sub: decode_msgpack(sub), filter=True)

    print("Analysis of msgpack format:")
    for i, (start, end, data) in enumerate(results):
        print(f"  [{i:2d}] {start:4d}-{end:4d}: {str(data)}")

    return results

def decode_msgpack(data: bytes) -> Any:
    return msgpack.unpackb(data, strict_map_key=False)

def decrypt(data: bytes, key: bytes, iv: bytes) -> bytes:
    cipher = Cipher(algorithms.AES(key), modes.CBC(iv))
    decryptor = cipher.decryptor()

    decrypted_padded = decryptor.update(data) + decryptor.finalize()

    unpadder = padding.PKCS7(128).unpadder()
    decrypted_content = unpadder.update(decrypted_padded) + unpadder.finalize()

    return decrypted_content

def md5(data: str) -> bytes:
    return hashlib.md5((data + 'co!=Y;(UQCGxJ_n82').encode()).digest()

def analyze_decrypt(data: bytes, key: bytes, iv: bytes) -> List[bytes]:
    print(f"Encrypted Data has {len(data)} bytes")
    results = try_find(data, lambda sub: decrypt(sub, key, iv), filter=True)

    print("Analysis of decryption attempts:")
    for i, (start, end, data) in enumerate(results):
        print(f"  [{i:2d}] {start:4d}-{end:4d}: {str(data)}")

    return [v for _, _, v in results]

def decrypt_req(data: bytes, key: bytes, iv: bytes):
    key2 = data[-32:]
    assert key == key2
    # REDACTED: Replace with your own UDID prefix if needed for validation
    # assert iv == 'YOUR_UDID_PREFIX_HERE'.encode()
    header_length = int.from_bytes(data[:4], byteorder='little')
    header = data[:4 + header_length]
    decrypt_req_header(header)
    body = data[4 + header_length:-32]
    unencrypted = decrypt(body, key, iv)
    msgpack_length = int.from_bytes(unencrypted[:4], byteorder='little')
    msgpack_data = unencrypted[4:]
    assert msgpack_length == len(msgpack_data)
    print(f"Decrypted request data")
    object = decode_msgpack(msgpack_data)
    print(f"{object}")

def decrypt_req_header(header: bytes):
    print("Unknown header stuff :")
    offset = int.from_bytes(header[:4], byteorder='little')
    part1 = header[4:56] # Umamusume header (Constant)
    part2 = header[56:72] # hex2bin call 1 (Same for first message, SessionId, starts out as md5(viewerid + udid), then md5(res.sid))
    part3 = header[72:88] # hex2bin call 2 (this is the udid, constant random 16 bytes)
    part4 = header[88:120] # GenRandomBytes nr. 1 (Random 32 bytes)
    part5 = header[120:168] # frombase64 call 1 (Constant, probably auth key)
    assert offset == len(header) - 4
    assert part1 == b"k \xe2\xabl1\x130\xf7a\xd77\xce?0%u\x08Pf^\xeaX\xb67/\x8d/WP\x1e\xb3D\xbd\xb7'\n\x90g\xf5\xb6<\xd6\x1f\x15,\xfb\x98l\xbf\xbfz"
    # REDACTED: Replace with your own UDID bytes if needed for validation
    # assert part3 == b'YOUR_UDID_BYTES_HERE________________'
    # REDACTED: Replace with your own auth_key bytes if needed for validation
    # assert part5 == b'YOUR_48_BYTE_AUTH_KEY_HERE_____________________xyz'
    print(f"Session ID (Len: {len(part2)}): {part2.hex()}")

def decrypt_res(data: bytes, key: bytes, iv: bytes):
    key2 = data[-32:]
    assert key == key2
    # REDACTED: Replace with your own UDID prefix if needed for validation
    # assert iv == 'YOUR_UDID_PREFIX_HERE'.encode()
    unencrypted = decrypt(data[:-32], key, iv)
    msgpack_length = int.from_bytes(unencrypted[:4], byteorder='little')
    msgpack_data = unencrypted[4:]
    assert msgpack_length == len(msgpack_data)
    print(f"Decrypted response data")
    object = decode_msgpack(msgpack_data)
    print(f"{object}")


# Notebook
samples_path = Path(__file__).parent / "samples_full"

sample1 = load_json(samples_path / "01.json")

key = decode_base64(sample1.req_key)
iv = decode_base64(sample1.req_iv)
encrypted = decode_base64(sample1.req_compressed)
decrypt_req(encrypted, key, iv)

print("Reference Response 1:")
res = decode_base64(sample1.res_uncompressed)
print(decode_msgpack(res))

sample2 = load_json(samples_path / "02.json")

key = decode_base64(sample2.req_key)
iv = decode_base64(sample2.req_iv)
encrypted = decode_base64(sample2.req_compressed)
decrypt_req(encrypted, key, iv)

print("Reference Response 2:")
res = decode_base64(sample2.res_uncompressed)
pprint.pp(decode_msgpack(res), depth=2)
