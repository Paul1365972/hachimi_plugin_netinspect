#!/usr/bin/env python3
"""
Cryptographic functions for the Umamusume protocol.
"""

import hashlib
import secrets
import base64
from cryptography.hazmat.primitives.ciphers import Cipher, algorithms, modes
from cryptography.hazmat.primitives import padding
from .constants import MD5_SALT


def generate_random_bytes(length: int) -> bytes:
    """Generate random bytes."""
    return secrets.token_bytes(length)

def generate_random_encryption_key(length: int) -> bytes:
    """Generate cryptographically secure random bytes."""
    return encode_base64(generate_random_bytes(length))[:length]

def md5_hash(data: str) -> bytes:
    """Calculate MD5 hash with protocol salt."""
    return hashlib.md5((data + MD5_SALT).encode()).digest()

def encode_base64(data: bytes) -> str:
    """Encodes the bytes as a base64 string"""
    return base64.b64encode(data)

def decode_base64(data: str) -> bytes:
    """Decodes the base64 string into bytes"""
    return base64.b64decode(data)

def generate_session_id(viewer_id: str, udid: str) -> str:
    """Generate initial session ID from viewer ID and UDID."""
    return md5_hash(viewer_id + udid).hex()


def update_session_id(response_sid: str) -> str:
    """Update session ID from server response."""
    return md5_hash(response_sid).hex()


def get_iv_from_udid(udid: str) -> bytes:
    """Extract IV from UDID (first 16 chars without dashes)."""
    clean_udid = udid.replace('-', '')
    return clean_udid[:16].encode('utf-8')


def encrypt_data(data: bytes, key: bytes, iv: bytes) -> bytes:
    """Encrypt data using AES-256-CBC with PKCS7 padding."""
    # Apply PKCS7 padding
    padder = padding.PKCS7(128).padder()
    padded_data = padder.update(data) + padder.finalize()

    # Encrypt
    cipher = Cipher(algorithms.AES(key), modes.CBC(iv))
    encryptor = cipher.encryptor()
    encrypted_data = encryptor.update(padded_data) + encryptor.finalize()

    return encrypted_data


def decrypt_data(encrypted_data: bytes, key: bytes, iv: bytes) -> bytes:
    """Decrypt data using AES-256-CBC and remove PKCS7 padding."""
    # Decrypt
    cipher = Cipher(algorithms.AES(key), modes.CBC(iv))
    decryptor = cipher.decryptor()
    decrypted_padded = decryptor.update(encrypted_data) + decryptor.finalize()

    # Remove padding
    unpadder = padding.PKCS7(128).unpadder()
    decrypted_data = unpadder.update(decrypted_padded) + unpadder.finalize()

    return decrypted_data
