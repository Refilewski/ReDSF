//! OpenXR 64-bit C ABI. Sizes and byte offsets calculated from the public
//! Khronos OpenXR-SDK headers openxr.h, openxr_platform.h and
//! openxr_loader_negotiation.h (Apache-2.0 OR MIT), with 8-byte pointers.
//! https://github.com/KhronosGroup/OpenXR-SDK/tree/main/include/openxr
//! No SDK or runtime is needed to run the test.
#[cfg(target_pointer_width = "64")]
#[test]
fn khronos_layouts() {
    let expected = "Posef 28 0 16
Fovf 16 0 4 8 12
LoaderInfo 40 0 4 8 16 20 24 32
RuntimeRequest 40 0 4 8 16 24 32
ApplicationInfo 272 0 128 132 260 264
InstanceCreateInfo 328 0 8 16 24 296 304 312 320
SystemGetInfo 24 0 8 16
SystemProperties 304 0 8 16 24 28 284 296
GraphicsRequirements 32 0 8 16 24
GraphicsBinding 48 0 8 16 24 32 40 44
SessionCreateInfo 32 0 8 16 24
SessionBeginInfo 24 0 8 16
SpaceCreateInfo 48 0 8 16 20
ConfigurationView 40 0 8 16 20 24 28 32 36
SwapchainCreateInfo 64 0 8 16 24 32 40 44 48 52 56 60
SwapchainImage 24 0 8 16
ImageWaitInfo 24 0 8 16
Bare 16 0 8
FrameState 40 0 8 16 24 32
FrameEndInfo 40 0 8 16 24 28 32
ViewLocateInfo 40 0 8 16 24 32
ViewState 24 0 8 16
View 64 0 8 16 44
SubImage 32 0 8 24
ProjectionView 96 0 8 16 44 64
LayerProjection 48 0 8 16 24 32 40
LayerQuad 112 0 8 16 24 32 40 72 100
EventBuffer 4016 0 8 16
EventState 40 0 8 16 24 32
ActionSetCreateInfo 216 0 8 16 80 208
ActionCreateInfo 224 0 8 16 80 84 88 96
Binding 16 0 8
ProfileBindings 40 0 8 16 24 32
AttachInfo 32 0 8 16 24
ActiveSet 16 0 8
SyncInfo 32 0 8 16 24
ActionInfo 32 0 8 16 24
StateBoolean 40 0 8 16 20 24 32
StateFloat 40 0 8 16 20 24 32
StateVector 48 0 8 16 24 32 40
HapticVibration 32 0 8 16 24 28";
    assert_eq!(dsf::xr::layouts().trim(), expected);
}
