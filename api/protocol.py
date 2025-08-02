#!/usr/bin/env python3
"""
Protocol message formatting and HTTP request building.
"""

import msgpack
from typing import Dict, Any, Tuple
from .constants import UMA_HEADER, API_BASE_URL, HEADERS_TEMPLATE, ENDPOINTS
from .crypto import encrypt_data, decrypt_data, generate_random_bytes, get_iv_from_udid, encode_base64, decode_base64
from .config import UserConfig


class ProtocolMessage:
    """Handles protocol message formatting and encryption."""

    def __init__(self, config: UserConfig, session_id: str):
        self.config = config
        self.session_id = session_id
        self.iv = get_iv_from_udid(config.udid)

    def build_header(self) -> bytes:
        """Build the request header."""
        # Convert session ID and UDID to binary
        session_id_bin = bytes.fromhex(self.session_id)
        udid_bin = bytes.fromhex(self.config.udid.replace('-', ''))

        # Generate random bytes (32 bytes)
        random_bytes = generate_random_bytes(32)

        # Assemble header (without length prefix)
        header_content = (
            UMA_HEADER +           # 52 bytes
            session_id_bin +       # 16 bytes
            udid_bin +             # 16 bytes
            random_bytes +         # 32 bytes
            self.config.auth_key   # 48 bytes
        )

        # Add length prefix (4 bytes, little-endian)
        header_length = len(header_content).to_bytes(4, byteorder='little')

        return header_length + header_content

    def build_body(self, data: Any) -> bytes:
        """Build and encrypt the request body. Returns encrypted_body."""
        # Serialize data to msgpack
        msgpack_data = msgpack.packb(data)

        # Create length prefix
        length_prefix = len(msgpack_data).to_bytes(4, byteorder='little')

        # Combine length + data
        plaintext = length_prefix + msgpack_data

        # Generate encryption key
        key = generate_random_bytes(32)

        # Encrypt the plaintext
        encrypted_data = encrypt_data(plaintext, key, self.iv)

        # Body format: encrypted_data + key
        body = encrypted_data + key

        return body

    def build_request(self, endpoint: str, data: Any) -> Tuple[str, Dict[str, str], bytes]:
        """Build complete HTTP request."""
        # Build header and body
        header = self.build_header()
        print(f"Header: {header}")
        print(f"Body: {data}")
        body = self.build_body(data)

        # Combine header + body for request payload
        payload = header + body
        encoded_payload = encode_base64(payload)

        # Build URL
        url = f"{API_BASE_URL}/{endpoint}"

        # Build HTTP headers
        headers = HEADERS_TEMPLATE.copy()
        headers["SID"] = self.session_id
        headers["ViewerID"] = str(self.config.viewer_id)

        return url, headers, encoded_payload

    def parse_response(self, response_data: bytes) -> Any:
        """Parse and decrypt response data."""
        data = decode_base64(response_data)

        if len(data) < 32:
            raise ValueError(f"Response data too short: {len(data)} bytes (need at least 32)")

        # Extract key (last 32 bytes)
        key = data[-32:]
        encrypted_data = data[:-32]

        if len(encrypted_data) == 0:
            raise ValueError("No encrypted data found in response")

        try:
            # Decrypt
            decrypted = decrypt_data(encrypted_data, key, self.iv)
        except Exception as e:
            raise ValueError(f"Failed to decrypt response data: {e}")

        if len(decrypted) < 4:
            raise ValueError(f"Decrypted data too short: {len(decrypted)} bytes (need at least 4)")

        # Extract length and msgpack data
        msgpack_length = int.from_bytes(decrypted[:4], byteorder='little')
        msgpack_data = decrypted[4:]

        if len(msgpack_data) != msgpack_length:
            raise ValueError(f"Msgpack length mismatch: expected {msgpack_length}, got {len(msgpack_data)}")

        try:
            # Deserialize msgpack
            return msgpack.unpackb(msgpack_data, strict_map_key=False)
        except Exception as e:
            raise ValueError(f"Failed to parse msgpack data: {e}")


def create_start_session_request(config: UserConfig) -> Any:
    """Create start_session request data."""
    msg = config.get_base_message_object()
    return msg


def create_login_request(config: UserConfig) -> Any:
    """Create load/index (login) request data."""
    msg = config.get_base_message_object()
    return msg


def create_friend_search_request(config: UserConfig, friend_viewer_id: int) -> Any:
    """Create friend/search request data."""
    msg = config.get_base_message_object()
    msg["friend_viewer_id"] = friend_viewer_id
    return msg
