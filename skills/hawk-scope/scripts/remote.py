"""Call a shared Hawk Scope server's /v1 API with the Python standard library.

The token comes from HAWK_SCOPE_TOKEN and is never written to evidence. Responses
use the same envelope as the CLI, so callers classify them the same way.
"""
import json
import os
import socket
import urllib.error
import urllib.parse
import urllib.request

TOKEN_VARIABLE = 'HAWK_SCOPE_TOKEN'


class Unreachable(Exception):
    """The request never got an HTTP response."""


def check_base(base):
    """Return the server address without a trailing slash, or raise ValueError."""
    parsed = urllib.parse.urlsplit(base or '')
    local = parsed.hostname in ('localhost', '127.0.0.1', '::1')
    if parsed.scheme not in ('https', 'http') or not parsed.hostname or (
            parsed.scheme == 'http' and not local):
        raise ValueError('Give the server address, such as https://scope.example.org; '
                         'plain http is only for this computer')
    if parsed.path not in ('', '/') or parsed.query or parsed.fragment:
        raise ValueError('Give the server address without a path')
    return base.rstrip('/')


def token():
    value = os.environ.get(TOKEN_VARIABLE, '').strip()
    if not value:
        raise ValueError('Set HAWK_SCOPE_TOKEN to a token from the server\'s /tokens page')
    return value


def address(base, path, params=None):
    """The full URL for a path, with only the parameters that have values."""
    query = {k: v if not isinstance(v, bool) else str(v).lower()
             for k, v in (params or {}).items() if v is not None and v is not False}
    url = base + path
    return url + ('?' + urllib.parse.urlencode(query) if query else '')


def call(method, url, body=None, timeout=150):
    """Send a request; return (HTTP status, raw text). Raises Unreachable or TimeoutError."""
    data = None if body is None else json.dumps(body).encode('utf-8')
    request = urllib.request.Request(url, data=data, method=method)
    request.add_header('Authorization', 'Bearer ' + token())
    request.add_header('Accept', 'application/json')
    if data is not None:
        request.add_header('Content-Type', 'application/json')
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            return response.status, response.read().decode('utf-8', errors='replace')
    except urllib.error.HTTPError as error:
        with error:
            return error.code, error.read().decode('utf-8', errors='replace')
    except (TimeoutError, socket.timeout):
        raise TimeoutError('No response before the deadline')
    except urllib.error.URLError as error:
        if isinstance(error.reason, (TimeoutError, socket.timeout)):
            raise TimeoutError('No response before the deadline')
        raise Unreachable("Can't reach the server: {}".format(error.reason))
