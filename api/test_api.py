#!/usr/bin/env python3
"""
Test script for the Umamusume API client.

This script demonstrates usage of the API by sending the three main message types:
1. start_session - Initialize session
2. login (load/index) - Perform login/get game state
3. friend_search - Example game action

Usage:
    python -m api.test_api
"""

import json
from .client import UmamusumeAPIClient
from .config import UserConfig


def main():
    """Test the API with the three main message types."""
    print("=== Umamusume API Test ===\n")

    # Create user configuration with YOUR OWN values
    # IMPORTANT: Replace all placeholder values below with your actual credentials
    config = UserConfig(
        # User identifiers - REPLACE THESE WITH YOUR VALUES
        viewer_id=YOUR_VIEWER_ID_HERE,  # Your numeric viewer ID
        udid="YOUR-UDID-HERE-xxxx-xxxx-xxxx-xxxxxxxxxxxx",  # Format: "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
        auth_key=b'YOUR_48_BYTE_AUTH_KEY_HERE_____________xyz',  # 48 bytes auth key

        # Device information - REPLACE WITH YOUR DEVICE INFO
        device_id="YOUR_40_CHARACTER_DEVICE_ID_HERE______",  # 40 character hex string
        device_name="XXX",
        graphics_device_name="XXX",
        platform_os_version="XXX",

        # Network info - REPLACE IP ADDRESS
        ip_address="YOUR.IP.ADDRESS.HERE",
        carrier="",
        locale="JPN",

        # Steam credentials - REPLACE WITH YOUR STEAM INFO (if using Steam)
        steam_id="YOUR_STEAM_ID_HERE",
        steam_session_ticket="YOUR_STEAM_SESSION_TICKET_HERE_________________________________________________________________________________________________________________________________________________________________________________________________________________________"
    )

    # Create API client
    client = UmamusumeAPIClient(config)

    # Test 1: Start Session
    print("1. Starting session...")
    session_response = client.start_session()
    print(f"   Session ID: {client.get_session_id()}")
    print(f"   Response code: {session_response.get('response_code', 'N/A')}")

    if "data" in session_response:
        data = session_response["data"]
        print(f"   Resource version: {data.get('resource_version', 'N/A')}")
        print(f"   Tutorial: {data.get('is_tutorial', 'N/A')}")
    print()
    with open('01.json', 'w') as f:
        json.dump(session_response, f, indent=4)

    # Test 2: Login (load/index)
    print("2. Performing login...")
    login_response = client.login()
    print(f"   Session ID: {client.get_session_id()}")
    print(f"   Response code: {login_response.get('response_code', 'N/A')}")

    if "data_headers" in login_response:
        headers = login_response["data_headers"]
        print(f"   Server time: {headers.get('servertime', 'N/A')}")
        print(f"   Result code: {headers.get('result_code', 'N/A')}")

    if "data" in login_response:
        data = login_response["data"]
        print(f"   User birth: {data.get('user_birth', 'N/A')}")
        print(f"   Res version: {data.get('res_version', 'N/A')}")
    print()
    with open('02.json', 'w') as f:
        json.dump(login_response, f, indent=4)

    # Test 3: Friend Search (example game action)
    print("3. Testing friend search...")
    friend_id = 123456789  # Example friend ID
    friend_response = client.friend_search(friend_id)
    print(f"   Session ID: {client.get_session_id()}")
    print(f"   Response code: {friend_response.get('response_code', 'N/A')}")
    print()
    with open('03.json', 'w') as f:
        json.dump(friend_response, f, indent=4)

    print("=== All tests completed successfully! ===")


if __name__ == "__main__":
    main()
