#!/usr/bin/env python3
"""
Main API client for the Umamusume protocol.
"""

import requests
from typing import Dict, Any, Optional
from .config import UserConfig
from .protocol import ProtocolMessage, create_start_session_request, create_login_request, create_friend_search_request
from .crypto import generate_session_id, update_session_id
from .constants import ENDPOINTS


def _validate_response(response_data: Dict[str, Any]) -> None:
    """Validate API response structure and codes."""
    if "response_code" not in response_data:
        raise ValueError("Response missing required 'response_code' field")

    if response_data["response_code"] != 1:
        raise ValueError(f"API returned error response_code: {response_data['response_code']}")

    if "data_headers" not in response_data:
        raise ValueError("Response missing required 'data_headers' field")

    if "sid" not in response_data["data_headers"]:
        raise ValueError("Response data_headers missing required 'sid' field")

    # Validate result_code in data_headers if present
    if "result_code" in response_data["data_headers"] and response_data["data_headers"]["result_code"] != 1:
        raise ValueError(f"API returned error result_code: {response_data['data_headers']['result_code']}")


class UmamusumeAPIClient:
    """Main API client for Umamusume protocol."""

    def __init__(self, config: UserConfig):
        self.config = config
        self.session_id: Optional[str] = None
        self.session = requests.Session()

    def start_session(self) -> Dict[str, Any]:
        """Start a new session (tool/start_session)."""
        # Generate initial session ID
        self.session_id = generate_session_id(str(self.config.viewer_id), self.config.udid)

        # Create protocol message handler
        protocol = ProtocolMessage(self.config, self.session_id)

        # Build request
        url, headers, payload = protocol.build_request(
            ENDPOINTS["start_session"],
            create_start_session_request(self.config)
        )

        # Send request
        response = self.session.post(url, headers=headers, data=payload)
        response.raise_for_status()

        # Parse response
        response_data = protocol.parse_response(response.content)

        # Validate response
        _validate_response(response_data)

        # Update session ID
        self.session_id = update_session_id(response_data["data_headers"]["sid"])

        return response_data

    def login(self) -> Dict[str, Any]:
        """Perform login (load/index)."""
        if not self.session_id:
            raise ValueError("No active session. Call start_session() first.")

        # Create protocol message handler
        protocol = ProtocolMessage(self.config, self.session_id)

        # Build request
        url, headers, payload = protocol.build_request(
            ENDPOINTS["login"],
            create_login_request(self.config)
        )

        # Send request
        response = self.session.post(url, headers=headers, data=payload)
        # TODO
        with open('x.json', 'w') as f:
            import json
            json.dump(protocol.parse_response(response.content), f, indent=4)
        response.raise_for_status()

        # Parse response
        response_data = protocol.parse_response(response.content)

        # Validate response
        _validate_response(response_data)

        # Update session ID
        self.session_id = update_session_id(response_data["data_headers"]["sid"])

        return response_data

    def friend_search(self, friend_viewer_id: int) -> Dict[str, Any]:
        """Search for a friend (friend/search)."""
        if not self.session_id:
            raise ValueError("No active session. Call start_session() first.")

        # Create protocol message handler
        protocol = ProtocolMessage(self.config, self.session_id)

        # Build request
        url, headers, payload = protocol.build_request(
            ENDPOINTS["friend_search"],
            create_friend_search_request(self.config, friend_viewer_id)
        )

        # Send request
        response = self.session.post(url, headers=headers, data=payload)
        response.raise_for_status()

        # Parse response
        response_data = protocol.parse_response(response.content)

        # Validate response
        _validate_response(response_data)

        # Update session ID
        self.session_id = update_session_id(response_data["data_headers"]["sid"])

        return response_data

    def send_custom_request(self, endpoint: str, data: Any) -> Any:
        """Send a custom request to any endpoint."""
        if not self.session_id:
            raise ValueError("No active session. Call start_session() first.")

        # Create protocol message handler
        protocol = ProtocolMessage(self.config, self.session_id)

        # Build request
        raise "We should add the base data object from config here"
        url, headers, payload = protocol.build_request(endpoint, data)

        # Send request
        response = self.session.post(url, headers=headers, data=payload)
        response.raise_for_status()

        # Parse response
        response_data = protocol.parse_response(response.content)

        # Validate response
        _validate_response(response_data)

        # Update session ID
        self.session_id = update_session_id(response_data["data_headers"]["sid"])

        return response_data

    def get_session_id(self) -> Optional[str]:
        """Get current session ID."""
        return self.session_id
