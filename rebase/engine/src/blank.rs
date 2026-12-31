//! A graphics card that does nothing: the few answers of Vulkan that the engine needs to start, and silence for everything else.
//! With it the whole game runs without a card, a driver or a window (`ReDSF.exe --try x.play`, see play.rs): the same code as for the player, only nothing is drawn and pictures cannot be read back.
//! Every function gets its arguments in registers or on the caller's stack, so one that takes none may stand for any other (true for the 64-bit systems the engine is built for).
use crate::vk::*;
use std::{collections::HashMap, ffi::{c_char, c_void, CStr}, sync::{atomic::{AtomicBool, AtomicU64, Ordering::Relaxed}, Mutex, OnceLock}};

static ON: AtomicBool = AtomicBool::new(false);
/// Before `gpu::start`
pub fn choose() { ON.store(true, Relaxed); }
pub fn on() -> bool { ON.load(Relaxed) }

/// Handles and addresses: never 0, never twice. An address gets as much room as its buffer has
static NEXT: AtomicU64 = AtomicU64::new(1 << 32);
fn next(room: u64) -> u64 { NEXT.fetch_add(room.next_multiple_of(4096).max(4096), Relaxed) }
/// How large the buffers and blocks of memory are, by their handles
fn sizes() -> std::sync::MutexGuard<'static, HashMap<u64, u64>> { static S: OnceLock<Mutex<HashMap<u64, u64>>> = OnceLock::new(); S.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner()) }

extern "system" fn nothing() -> u64 { 0 }
extern "system" fn none(_: u64, _: u64, n: *mut u32) -> i32 { unsafe { *n = 0; } 0 }
extern "system" fn no_layers(n: *mut u32, _: *mut c_void) -> i32 { unsafe { *n = 0; } 0 }
extern "system" fn no_offers(_: *const c_char, n: *mut u32, _: *mut c_void) -> i32 { unsafe { *n = 0; } 0 }
extern "system" fn start(_: *const c_void, _: *const c_void, out: *mut u64) -> i32 { unsafe { *out = next(0); } 0 }
extern "system" fn make(_: u64, _: *const c_void, _: *const c_void, out: *mut u64) -> i32 { unsafe { *out = next(0); } 0 }
/// Nothing of these shaders may reach the file of shaders that the real card has kept
extern "system" fn refuse() -> i32 { -1 }
extern "system" fn cards(_: u64, n: *mut u32, out: *mut u64) -> i32 { unsafe { *n = 1; if !out.is_null() { *out = 1; } } 0 }
extern "system" fn queues(_: u64, n: *mut u32, out: *mut VkQueueFamilyProperties) { unsafe { *n = 1; if !out.is_null() { *out = VkQueueFamilyProperties { queueFlags: 7, queueCount: 1, ..Default::default() }; } } }
extern "system" fn memories(_: u64, out: *mut VkPhysicalDeviceMemoryProperties) {
    let mut m = VkPhysicalDeviceMemoryProperties { memoryTypeCount: 2, memoryHeapCount: 1, ..Default::default() }; m.memoryTypes[0].propertyFlags = VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT as u32;
    m.memoryTypes[1].propertyFlags = (VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT | VK_MEMORY_PROPERTY_HOST_CACHED_BIT) as u32; (m.memoryHeaps[0].size, m.memoryHeaps[0].flags) = (16 << 30, VK_MEMORY_HEAP_DEVICE_LOCAL_BIT as u32); unsafe { *out = m; }
}
extern "system" fn formats(_: u64, _: VkFormat, out: *mut VkFormatProperties) { unsafe { *out = VkFormatProperties { linearTilingFeatures: !0, optimalTilingFeatures: !0, bufferFeatures: !0 }; } }
/// What hangs behind a question to Vulkan: kind and the next one
#[repr(C)] struct Link { kind: VkStructureType, next: *mut Link }
extern "system" fn features(_: u64, q: *mut VkPhysicalDeviceFeatures2) {
    // SAFETY: every structure is as long as its kind says; behind the head all of them hold only switches of 32 bits. The kinds not named here (rays, Anti-Lag) stay off
    unsafe { let all = |p: *mut Link, size: usize| { let head = size_of::<Link>(); std::slice::from_raw_parts_mut(p.cast::<u8>().add(head).cast::<u32>(), (size - head) / 4).fill(1); };
        let mut p: *mut Link = q.cast(); while !p.is_null() { match (*p).kind {
            VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2 => all(p, size_of::<VkPhysicalDeviceFeatures2>()), VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES => all(p, size_of::<VkPhysicalDeviceVulkan11Features>()),
            VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES => all(p, size_of::<VkPhysicalDeviceVulkan12Features>()), VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES => all(p, size_of::<VkPhysicalDeviceVulkan13Features>()), _ => {}
        } p = (*p).next; } }
}
extern "system" fn about(_: u64, q: *mut VkPhysicalDeviceProperties2) {
    // SAFETY: as above
    unsafe { let mut p: *mut Link = q.cast(); while !p.is_null() { match (*p).kind {
        VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2 => { let a = &mut (*p.cast::<VkPhysicalDeviceProperties2>()).properties; a.apiVersion = 3 << 12 | 1 << 22; for (to, c) in a.deviceName.iter_mut().zip(b"no card\0") { *to = *c as c_char; } (a.limits.timestampPeriod, a.limits.minStorageBufferOffsetAlignment, a.limits.maxStorageBufferRange, a.limits.bufferImageGranularity) = (1., 16, !0, 1); }
        VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_PROPERTIES => { let a = &mut *p.cast::<VkPhysicalDeviceVulkan12Properties>(); for n in [&mut a.maxPerStageDescriptorUpdateAfterBindSampledImages, &mut a.maxDescriptorSetUpdateAfterBindSampledImages, &mut a.maxPerStageDescriptorUpdateAfterBindStorageImages, &mut a.maxDescriptorSetUpdateAfterBindStorageImages, &mut a.maxPerStageUpdateAfterBindResources] { *n = 1 << 20; } } _ => {}
    } p = (*p).next; } }
}
extern "system" fn buffer(_: u64, i: *const VkBufferCreateInfo, _: *const c_void, out: *mut u64) -> i32 { unsafe { let n = (*i).size; let h = next(n); sizes().insert(h, n); *out = h; } 0 }
extern "system" fn gone(_: u64, h: u64) { sizes().remove(&h); }
extern "system" fn need_buffer(_: u64, h: u64, out: *mut VkMemoryRequirements) { unsafe { *out = VkMemoryRequirements { size: sizes().get(&h).copied().unwrap_or(0), alignment: 256, memoryTypeBits: 3 }; } }
extern "system" fn need_image(_: u64, _: u64, out: *mut VkMemoryRequirements) { unsafe { *out = VkMemoryRequirements { size: 1024, alignment: 1024, memoryTypeBits: 1 }; } }
extern "system" fn address(_: u64, i: *const VkBufferDeviceAddressInfo) -> u64 { unsafe { (*i).buffer } }
extern "system" fn memory(_: u64, i: *const VkMemoryAllocateInfo, _: *const c_void, out: *mut u64) -> i32 { unsafe { let h = next(0); sizes().insert(h, (*i).allocationSize); *out = h; } 0 }
/// Only what the processor writes to has bytes behind it. It stays until the end of the program, as with the real card
extern "system" fn map(_: u64, h: u64, _: u64, _: u64, _: u32, out: *mut *mut c_void) -> i32 {
    let n = sizes().get(&h).copied().unwrap_or(0) as usize; let Ok(l) = std::alloc::Layout::from_size_align(n.max(4096), 4096) else { return -1 }; let p = unsafe { std::alloc::alloc_zeroed(l) }; if p.is_null() { return -1; } unsafe { *out = p.cast(); } 0
}

/// Stands for vkGetInstanceProcAddr and vkGetDeviceProcAddr
// SAFETY: only called like those two, with a name that ends in a zero (vk.rs, gpu.rs)
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "system" fn get(_: u64, name: *const c_char) -> *const c_void {
    macro_rules! f { ($f:expr) => { $f as *const c_void } }
    match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"vkCreateInstance" => f!(start), b"vkGetDeviceProcAddr" => f!(get), b"vkEnumerateInstanceLayerProperties" => f!(no_layers), b"vkEnumerateInstanceExtensionProperties" => f!(no_offers), b"vkEnumerateDeviceExtensionProperties" => f!(none),
        b"vkEnumeratePhysicalDevices" => f!(cards), b"vkGetPhysicalDeviceQueueFamilyProperties" => f!(queues), b"vkGetPhysicalDeviceMemoryProperties" => f!(memories), b"vkGetPhysicalDeviceFormatProperties" => f!(formats), b"vkGetPhysicalDeviceFeatures2" => f!(features), b"vkGetPhysicalDeviceProperties2" => f!(about),
        b"vkCreatePipelineCache" => f!(refuse), b"vkCreateGraphicsPipelines" | b"vkCreateComputePipelines" => f!(nothing), b"vkCreateBuffer" => f!(buffer), b"vkDestroyBuffer" => f!(gone), b"vkGetBufferMemoryRequirements" => f!(need_buffer), b"vkGetImageMemoryRequirements" => f!(need_image), b"vkGetBufferDeviceAddress" => f!(address),
        b"vkAllocateMemory" => f!(memory), b"vkMapMemory" => f!(map), n if n.starts_with(b"vkCreate") => f!(make), _ => f!(nothing),
    }
}
