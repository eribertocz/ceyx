"""The keys and the signatures of the stand-in identity provider: compact JWS (RFC 7515).

The RSA key is invented for the run (TST-1.5): its primes are drawn from a seeded generator, so
that the same seed gives the same key. Only the standard library is used.
"""
import base64
import hashlib
import hmac
import json
import random

PUBLIC_EXPONENT = 65537
PRIME_BITS = 1024
MILLER_RABIN_ROUNDS = 40
# The DigestInfo prefix of SHA-256 in an EMSA-PKCS1-v1_5 encoding (RFC 8017, 9.2).
SHA256_DIGEST_INFO = bytes.fromhex("3031300d060960864801650304020105000420")


def base64url(data):
    """The unpadded base64url text of `data`."""
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode("ascii")


def integer_bytes(number):
    """The big-endian bytes of the non-negative `number`, without leading zeros."""
    return number.to_bytes(max(1, (number.bit_length() + 7) // 8), "big")


def is_probable_prime(candidate, generator):
    """Whether `candidate` passes Miller-Rabin with bases drawn from `generator`."""
    if candidate < 4:
        return candidate in (2, 3)
    if candidate % 2 == 0:
        return False
    odd, twos = candidate - 1, 0
    while odd % 2 == 0:
        odd, twos = odd // 2, twos + 1
    for _ in range(MILLER_RABIN_ROUNDS):
        witness = pow(generator.randrange(2, candidate - 1), odd, candidate)
        if witness in (1, candidate - 1):
            continue
        for _ in range(twos - 1):
            witness = pow(witness, 2, candidate)
            if witness == candidate - 1:
                break
        else:
            return False
    return True


def prime(generator):
    """A prime of `PRIME_BITS` bits, coprime with the public exponent."""
    while True:
        candidate = generator.getrandbits(PRIME_BITS) | (1 << (PRIME_BITS - 1)) | (1 << (PRIME_BITS - 2)) | 1
        if candidate % PUBLIC_EXPONENT != 1 and is_probable_prime(candidate, generator):
            return candidate


class RsaKey:
    """An invented RSA key of 2048 bits that signs RS256 (RFC 7518, 3.3)."""

    def __init__(self, seed, kid):
        generator = random.Random(seed)
        first, second = prime(generator), prime(generator)
        while second == first:
            second = prime(generator)
        self.kid = kid
        self.modulus = first * second
        self.private_exponent = pow(PUBLIC_EXPONENT, -1, (first - 1) * (second - 1))

    def public_jwk(self):
        """The public key as a JWK."""
        return {
            "kty": "RSA",
            "use": "sig",
            "alg": "RS256",
            "kid": self.kid,
            "n": base64url(integer_bytes(self.modulus)),
            "e": base64url(integer_bytes(PUBLIC_EXPONENT)),
        }

    def sign(self, message):
        """The RSASSA-PKCS1-v1_5 signature of `message` with SHA-256."""
        length = (self.modulus.bit_length() + 7) // 8
        digest = SHA256_DIGEST_INFO + hashlib.sha256(message).digest()
        padded = b"\x00\x01" + b"\xff" * (length - len(digest) - 3) + b"\x00" + digest
        signature = pow(int.from_bytes(padded, "big"), self.private_exponent, self.modulus)
        return signature.to_bytes(length, "big")


def encoded(value):
    """The base64url text of the JSON of `value`."""
    return base64url(json.dumps(value, separators=(",", ":")).encode("utf-8"))


def compact(header, claims, sign):
    """The compact JWS of `claims` under `header`, signed by `sign` over its signing input."""
    signing_input = f"{encoded(header)}.{encoded(claims)}"
    return f"{signing_input}.{base64url(sign(signing_input.encode('ascii')))}"


def signed_rs256(key, claims, header_extra=None):
    """A JWS of `claims` signed RS256 with `key`, its `kid` in the header."""
    header = {"alg": "RS256", "typ": "JWT", "kid": key.kid, **(header_extra or {})}
    return compact(header, claims, key.sign)


def unsigned(claims):
    """A JWS of `claims` with the algorithm `none` and an empty signature."""
    return compact({"alg": "none", "typ": "JWT"}, claims, lambda _message: b"")


def signed_hs256(secret, claims, kid):
    """A JWS of `claims` with the symmetric algorithm HS256 and `secret`."""
    header = {"alg": "HS256", "typ": "JWT", "kid": kid}
    return compact(header, claims, lambda message: hmac.new(secret, message, hashlib.sha256).digest())
