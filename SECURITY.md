# Security Policy

## Supported Versions

JCAD and both helper libraries are prerelease. Security fixes target the latest
commit on the public default branch; no older alpha version currently has a
backport promise.

## Reporting A Vulnerability

Do not publish exploit details, malicious archives, denial-of-service fixtures, or
sensitive model data in a public issue. Use GitHub private vulnerability reporting
when it is available for this repository. If it is unavailable, open a minimal issue
requesting a private maintainer contact channel without including exploit details.

Include the affected commit/version, parser or validator, impact, minimal reproduction
conditions, and whether untrusted input is required. Remove credentials, private
URLs, customer data, and proprietary CAD content.

## Current Security Boundary

The reference helpers validate JSON shape and references, but they do not impose
application-specific byte, nesting, collection, expression, geometry, or compute
limits. Applications accepting untrusted JCAD must set those limits before parsing
or rebuilding. They must also isolate expensive solver/kernel work and reject
unsupported versions explicitly.

JCAD intentionally excludes executable code and runtime kernel handles. Extensions
are untrusted data and must not be executed merely because they are preserved.
