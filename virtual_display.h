#ifndef VIRTUAL_DISPLAY_H
#define VIRTUAL_DISPLAY_H

#include <CoreGraphics/CoreGraphics.h>
#include <CoreFoundation/CoreFoundation.h>
#include <CoreVideo/CoreVideo.h>
#include <IOSurface/IOSurface.h>

#ifdef __cplusplus
extern "C" {
#endif

// Forward declarations for private CoreGraphics types
typedef struct CGVirtualDisplay* CGVirtualDisplayRef;

// Virtual Display Descriptor Keys (CFString constants)
// These are the keys used in the descriptor dictionary passed to CGVirtualDisplayCreate
extern const CFStringRef kCGVirtualDisplayVendorID;
extern const CFStringRef kCGVirtualDisplayProductID;
extern const CFStringRef kCGVirtualDisplaySerialNumber;
extern const CFStringRef kCGVirtualDisplayMaximumPixelsWide;
extern const CFStringRef kCGVirtualDisplayMaximumPixelsHigh;
extern const CFStringRef kCGVirtualDisplaySizeInMillimeters;
extern const CFStringRef kCGVirtualDisplayIsInterlaced;
extern const CFStringRef kCGVirtualDisplayName;

// Frame info structure passed to callback
typedef struct {
    uint32_t reserved1;
    uint32_t reserved2;
    uint32_t reserved3;
} CGVirtualDisplayFrameInfo;

// Callback block type for frame completion
// This receives rendered frames from the virtual display
typedef void (^CGVirtualDisplayFrameCompletionHandler)(
    IOSurfaceRef frameSurface,
    CVTimeStamp outputTime,
    CVTimeStamp frameTime,
    CGVirtualDisplayFrameInfo * _Nullable frameInfo
);

// Main Virtual Display API functions
// These are private APIs - use with caution!

// Creates a new virtual display
// Returns NULL on failure (e.g., permission denied)
CGVirtualDisplayRef _Nullable CGVirtualDisplayCreate(
    CFDictionaryRef descriptor,
    CGVirtualDisplayFrameCompletionHandler _Nullable callback,
    void * _Nullable userInfo
) __attribute__((weak_import));

// Gets the CGDirectDisplayID for a virtual display
CGDirectDisplayID CGVirtualDisplayGetDisplayID(
    CGVirtualDisplayRef display
) __attribute__((weak_import));

// Note: Virtual display lifecycle is managed through CFRetain/CFRelease
// When the last reference is released, the display is automatically destroyed

#ifdef __cplusplus
}
#endif

#endif // VIRTUAL_DISPLAY_H
