#include "secp256k1.h"
#include "secp256k1_extrakeys.h"
#include "secp256k1_schnorrsig.h"

void secp256k1_default_illegal_callback_fn(const char *str, void *data) {
    (void)str;
    (void)data;
}

void secp256k1_default_error_callback_fn(const char *str, void *data) {
    (void)str;
    (void)data;
}

int oracell_schnorr_verify(
    const unsigned char *sig64,
    const unsigned char *msg32,
    const unsigned char *pubkey32
) {
    secp256k1_xonly_pubkey pubkey;
    if (!secp256k1_xonly_pubkey_parse(secp256k1_context_static, &pubkey, pubkey32)) {
        return 0;
    }
    return secp256k1_schnorrsig_verify(secp256k1_context_static, sig64, msg32, 32, &pubkey);
}
