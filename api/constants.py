#!/usr/bin/env python3
"""
Protocol constants extracted from analysis and documentation.
"""

# MD5 salt for request/response hashing
MD5_SALT = "co!=Y;(UQCGxJ_n82"

# Constant protocol values
UMA_HEADER = bytes.fromhex(
    "6b20e2ab6c311330f761d737ce3f30257508506658ea58b6372f8d2f57501eb344bdb7270a9067f5b63cd61f152cfb986cbfbf7a"
)

# Network configuration
API_BASE_URL = "https://api.games.umamusume.com/umamusume"
USER_AGENT = "UnityPlayer/2019.4.31f1 (UnityWebRequest/1.0, libcurl/7.75.0-DEV)"
APP_VERSION = "1.9.11"
RES_VERSION = "10001100"
UNITY_VERSION = "2019.4.31f1"

# HTTP headers template
HEADERS_TEMPLATE = {
    "User-Agent": USER_AGENT,
    "Accept": "*/*",
    "Accept-Encoding": "deflate, gzip",
    "APP-VER": APP_VERSION,
    "RES-VER": RES_VERSION,
    "Content-Type": "application/x-msgpack",
    "Device": "4",
    "X-Unity-Version": UNITY_VERSION,
}

# Message endpoints
ENDPOINTS = {
    "start_session": "tool/start_session",
    "login": "load/index",
    "friend_search": "friend/search",
    "item_donate": "item/donate",
    "gacha_index": "gacha/index",
}
