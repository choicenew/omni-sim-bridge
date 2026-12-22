#ifndef OMNISIM_H
#define OMNISIM_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/** Opaque handle owning a CallTransportRouter instance. */
typedef struct RouterHandle RouterHandle;

/** Returns exponential reconnect backoff in milliseconds (1000..16000). */
uint64_t omnisim_backoff_ms(uint32_t attempt);

/** Allocates a new CallTransportRouter handle. Free with omnisim_router_free(). */
RouterHandle *omnisim_router_new(void);

/**
 * Pins a call to a transport ("ble", "vowlan", "relay", "sip") and generation.
 * Returns 0 on success, -1 on conflict or invalid arguments.
 */
int32_t omnisim_router_pin(
    RouterHandle *handle,
    const char *call_id,
    uint32_t generation,
    const char *transport_wire,
    uint32_t sim_slot
);

/**
 * Validates that a call envelope matches its pinned transport and generation.
 * Returns 1 if valid, 0 if rejected.
 */
int32_t omnisim_router_validate(
    const RouterHandle *handle,
    const char *call_id,
    uint32_t generation,
    const char *transport_wire
);

/**
 * Releases a pinned call from the router.
 * Returns 1 if a call was released, 0 if not found, -1 on invalid arguments.
 */
int32_t omnisim_router_release(RouterHandle *handle, const char *call_id);

/** Frees a RouterHandle allocated by omnisim_router_new(). Safe on NULL. */
void omnisim_router_free(RouterHandle *handle);

/** Returns a static null-terminated UTF-8 version string for omnisim-ffi. */
const char *omnisim_version(void);

#ifdef __cplusplus
}
#endif

#endif /* OMNISIM_H */
