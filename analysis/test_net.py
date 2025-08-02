#!/usr/bin/env python3
import base64
import msgpack
from pathlib import Path


def get_body(file_path):
    with open(file_path, 'r') as f:
        lines = f.readlines()

    last_line = [line for line in lines if line][-1]
    return last_line

def decode_base64(data):
    return base64.b64decode(data)

def find_msgpack(data, min_len = 100):
    results = []
    for start in range(len(data) - min_len):
        for end in range(start + min_len, len(data) + 1):
            try:
                decoded = msgpack.unpackb(data[start:end], strict_map_key=False)
                results.append((start, end, decoded))
            except:
                pass
    return results

def analyze(data):
    print(f"Data has {len(data)} bytes")
    msgpack_results = find_msgpack(data)

    print("Analysis of msgpack format:")
    for i, (start, end, data) in enumerate(msgpack_results[:3]):
        print(f"  [{i:2d}] {start:4d}-{end:4d}: {str(data)}")

    return msgpack_results

def compare(data1, data2, min_len = 4):
    print(f"Data1 len: {len(data1)}")
    print(f"Data2 len: {len(data2)}")

    ranges = []
    i = 0

    while i < min(len(data1), len(data2)):
        if data1[i] == data2[i]:
            start = i
            while i < min(len(data1), len(data2)) and data1[i] == data2[i]:
                i += 1
            if i - start >= min_len:
                ranges.append((start, i-1))
        else:
            i += 1

    print("Common ranges:")
    for start, end in ranges:
        print(f"  {start:4d}-{end:4d} ({end-start+1:4d} bytes): {data1[start:end+1]}")

samples_path = Path(__file__).parent / "samples_net"
data1 = decode_base64(get_body(samples_path / "start_session.txt"))
data2 = decode_base64(get_body(samples_path / "chat_polling_2.txt"))
data3 = decode_base64(get_body(samples_path / "first_clear_2.txt"))

analyze(data1)

compare(data1, data2)
