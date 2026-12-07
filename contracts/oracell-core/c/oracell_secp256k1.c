#include "secp256k1.c"

void secp256k1_default_illegal_callback_fn(const char *str, void *data) {
    (void)str;
    (void)data;
}

void secp256k1_default_error_callback_fn(const char *str, void *data) {
    (void)str;
    (void)data;
}

int oracell_schnorr_verify_payload(
    const unsigned char *sig64,
    const unsigned char *payload,
    size_t payload_len,
    const unsigned char *pubkey32
) {
    unsigned char digest[32];
    secp256k1_sha256 sha;
    secp256k1_sha256_initialize(&sha);
    secp256k1_sha256_write(&sha, payload, payload_len);
    secp256k1_sha256_finalize(&sha, digest);

    secp256k1_xonly_pubkey pubkey;
    if (!secp256k1_xonly_pubkey_parse(secp256k1_context_static, &pubkey, pubkey32)) {
        return 0;
    }
    return secp256k1_schnorrsig_verify(secp256k1_context_static, sig64, digest, 32, &pubkey);
}
