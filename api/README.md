# Umamusume Protocol API

## Installation

```bash
pip install -r requirements.txt
```

## Quick Start

```python
from api import UmamusumeAPIClient, UserConfig

# Configure your account details - ALL fields must be provided
config = UserConfig(
    # Required user identifiers
    viewer_id=618336105608,  # Your viewer ID
    udid="95319452-d1ba-4deb-b481-b45a6d4e3245",  # Your UDID
    auth_key=bytes.fromhex("db47c575fe56ee5a..."),  # Your 48-byte auth key

    # Device information
    device_id="c13fa2baea090198531a2163565980eb9206412b",
    device_name="Your Device Name",
    graphics_device_name="Your GPU",
    platform_os_version="Your OS Version",

    # Network info
    ip_address="192.168.1.100",

    # Optional platform credentials
    steam_id="your_steam_id",  # if using Steam
    steam_session_ticket="your_steam_ticket"  # if using Steam
)

# Create client and perform the standard three-step flow
client = UmamusumeAPIClient(config)

# 1. Start session
session_response = client.start_session()

# 2. Login
login_response = client.login()

# 3. Perform game actions
friend_response = client.friend_search(friend_id)
```

## Configuration

All protocol constants are centralized in `constants.py` for easy modification:

- MD5 salt
- UMA header
- API endpoints
- HTTP headers template

## Extending the API

### Adding New Endpoints

1. Add the endpoint to `ENDPOINTS` in `constants.py`
2. Create a request builder function in `protocol.py`
3. Add a method to `UmamusumeAPIClient` in `client.py`

### Example: Adding a new endpoint

```python
# In constants.py
ENDPOINTS["new_feature"] = "game/new_feature"

# In protocol.py
def create_new_feature_request(param1, param2):
    return {"param1": param1, "param2": param2}

# In client.py
def new_feature(self, param1, param2):
    if not self.session_id:
        raise ValueError("No active session. Call start_session() first.")

    protocol = ProtocolMessage(self.config, self.session_id)
    url, headers, payload = protocol.build_request(
        ENDPOINTS["new_feature"],
        create_new_feature_request(param1, param2)
    )

    response = self.session.post(url, headers=headers, data=payload)
    response.raise_for_status()

    response_data = protocol.parse_response(response.content)

    # Update session ID if provided
    if "data_headers" in response_data and "sid" in response_data["data_headers"]:
        self.session_id = update_session_id(response_data["data_headers"]["sid"])

    return response_data
```
