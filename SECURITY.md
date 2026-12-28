# Security Policy

## Reporting a vulnerability

Report a security issue privately with GitHub private vulnerability reporting:

https://github.com/orbitbits/smog/security/advisories/new

Do not open a public issue for a vulnerability.

## Verifying binary integrity

For security-conscious users, we provide cryptographic signatures for all releases. This ensures that the binaries you download haven't been tampered with.

The installer script checks the SHA256 of the binary only. It does not check the signature. To check the signature, follow the steps below.

## Prerequisites

* GPG (GNU Privacy Guard) installed on your system
* The project's public GPG key imported in your system's keyring

## Importing the Public Key

To verify signatures, you first need to import the project's public key:

```sh
# Import the public key from a keyserver (e.g., keys.openpgp.org)
gpg --keyserver keys.openpgp.org --recv-keys DE28149E82A46E5182C42E716FC4906130203368

# Or, download our public key at https://github.com/orbitbits/pubkey/blob/main/pubkey.asc
gpg --import pubkey.asc
```

Check the fingerprint before you trust the key. The fingerprint of the release key is:

```text
DE28 149E 82A4 6E51 82C4 2E71 6FC4 9061 3020 3368
```

Run `gpg --fingerprint` on the imported key and compare it with the line above.

## Verifying the Binary

After downloading the binary, the `SHA256SUMS` file and its signature file (`SHA256SUMS.sig`), verify the integrity:

```sh
# Download the binary, SHA256SUMS and SHA256SUMS.sig
# Example: smog-0.4.0-linux-x86_64, SHA256SUMS and SHA256SUMS.sig

# Verify the SHA256SUMS signature
gpg --verify SHA256SUMS.sig SHA256SUMS

# If valid, verify the binary against the checksums
sha256sum -c SHA256SUMS

# Both commands should show "Good signature" and "OK"
```

## What This Ensures

* **Authenticity**: The release was created by project maintainers (verified by GPG signature)
* **Integrity**: The binary hasn't been modified or corrupted (verified by SHA256 checksum)
* **Non-Repudiation**: The maintainers can be held accountable for releases
