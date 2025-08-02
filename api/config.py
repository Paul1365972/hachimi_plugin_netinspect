#!/usr/bin/env python3
"""
User configuration for the Umamusume API client.
"""

from dataclasses import dataclass
from typing import Optional


@dataclass
class UserConfig:
    """User configuration for API requests. All fields must be explicitly provided."""

    # Required user identifiers
    viewer_id: int
    udid: str  # Format: "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
    auth_key: bytes  # 48 bytes

    # Device information
    device_id: str  # 40 character hex string
    device_name: str
    graphics_device_name: str
    platform_os_version: str

    # Network/location info
    ip_address: str
    carrier: str = ""  # Can be empty
    locale: str = "JPN"  # Default to JPN but should be explicit

    # Platform-specific identifiers (optional)
    dmm_viewer_id: Optional[int] = None
    dmm_onetime_token: Optional[str] = None
    steam_id: Optional[str] = None
    steam_session_ticket: Optional[str] = None

    # Protocol settings
    keychain: int = 0
    device: int = 4

    def get_base_message_object(self) -> dict:
        """Convert config to dictionary format for API requests."""
        request_data = {
            "viewer_id": self.viewer_id,
            "device": self.device,
            "device_id": self.device_id,
            "device_name": self.device_name,
            "graphics_device_name": self.graphics_device_name,
            "ip_address": self.ip_address,
            "platform_os_version": self.platform_os_version,
            "carrier": self.carrier,
            "keychain": self.keychain,
            "locale": self.locale,
            "dmm_viewer_id": self.dmm_viewer_id,
            "dmm_onetime_token": self.dmm_onetime_token,
        }

        # Add Steam info if available
        if self.steam_id:
            request_data["steam_id"] = self.steam_id
        if self.steam_session_ticket:
            request_data["steam_session_ticket"] = self.steam_session_ticket

        return request_data
