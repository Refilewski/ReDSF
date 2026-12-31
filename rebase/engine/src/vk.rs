//! Written by vk.py from the official Vulkan headers (Khronos Group, Apache-2.0 OR MIT). Do not edit.
#![allow(non_snake_case, non_camel_case_types, clippy::too_many_arguments, clippy::missing_safety_doc, clippy::upper_case_acronyms, clippy::not_unsafe_ptr_arg_deref)] // the last one: every call of Vulkan takes pointers, and the callers in this program answer for them
use std::ffi::{c_char, c_void, CStr};

pub const VK_ACCELERATION_STRUCTURE_BUILD_TYPE_DEVICE_KHR: i32 = 1;
pub const VK_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL_KHR: i32 = 1;
pub const VK_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL_KHR: i32 = 0;
pub const VK_ACCESS_2_MEMORY_READ_BIT: u64 = 0x00008000;
pub const VK_ACCESS_2_MEMORY_WRITE_BIT: u64 = 0x00010000;
pub const VK_AMD_ANTI_LAG_EXTENSION_NAME: &CStr = c"VK_AMD_anti_lag";
pub const VK_ANTI_LAG_MODE_OFF_AMD: i32 = 2;
pub const VK_ANTI_LAG_MODE_ON_AMD: i32 = 1;
pub const VK_ANTI_LAG_STAGE_INPUT_AMD: i32 = 0;
pub const VK_ANTI_LAG_STAGE_PRESENT_AMD: i32 = 1;
pub const VK_ATTACHMENT_LOAD_OP_CLEAR: i32 = 1;
pub const VK_ATTACHMENT_LOAD_OP_LOAD: i32 = 0;
pub const VK_ATTACHMENT_STORE_OP_STORE: i32 = 0;
pub const VK_BLEND_FACTOR_ONE: i32 = 1;
pub const VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA: i32 = 7;
pub const VK_BUFFER_USAGE_ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_BIT_KHR: i32 = 524288;
pub const VK_BUFFER_USAGE_ACCELERATION_STRUCTURE_STORAGE_BIT_KHR: i32 = 1048576;
pub const VK_BUFFER_USAGE_INDEX_BUFFER_BIT: i32 = 64;
pub const VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT: i32 = 256;
pub const VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT: i32 = 131072;
pub const VK_BUFFER_USAGE_STORAGE_BUFFER_BIT: i32 = 32;
pub const VK_BUFFER_USAGE_TRANSFER_DST_BIT: i32 = 2;
pub const VK_BUFFER_USAGE_TRANSFER_SRC_BIT: i32 = 1;
pub const VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT: i32 = 16;
pub const VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_COMPACTION_BIT_KHR: i32 = 2;
pub const VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_BUILD_BIT_KHR: i32 = 8;
pub const VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_TRACE_BIT_KHR: i32 = 4;
pub const VK_COLOR_SPACE_EXTENDED_SRGB_LINEAR_EXT: i32 = 1000104002;
pub const VK_COLOR_SPACE_SRGB_NONLINEAR_KHR: i32 = 0;
pub const VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT: i32 = 1;
pub const VK_COMPARE_OP_GREATER_OR_EQUAL: i32 = 6;
pub const VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR: i32 = 1;
pub const VK_COPY_ACCELERATION_STRUCTURE_MODE_COMPACT_KHR: i32 = 1;
pub const VK_CULL_MODE_BACK_BIT: i32 = 2;
pub const VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT: i32 = 4096;
pub const VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT: i32 = 256;
pub const VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT: i32 = 2;
pub const VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT: i32 = 4;
pub const VK_DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT: i32 = 1;
pub const VK_DESCRIPTOR_BINDING_UPDATE_UNUSED_WHILE_PENDING_BIT: i32 = 2;
pub const VK_DESCRIPTOR_POOL_CREATE_UPDATE_AFTER_BIND_BIT: i32 = 2;
pub const VK_DESCRIPTOR_SET_LAYOUT_CREATE_UPDATE_AFTER_BIND_POOL_BIT: i32 = 2;
pub const VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE: i32 = 2;
pub const VK_DESCRIPTOR_TYPE_SAMPLER: i32 = 0;
pub const VK_DESCRIPTOR_TYPE_STORAGE_IMAGE: i32 = 3;
pub const VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER: i32 = 6;
pub const VK_DYNAMIC_STATE_SCISSOR: i32 = 1;
pub const VK_DYNAMIC_STATE_VIEWPORT: i32 = 0;
pub const VK_ERROR_OUT_OF_DATE_KHR: i32 = -1000001004;
pub const VK_ERROR_SURFACE_LOST_KHR: i32 = -1000000000;
pub const VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_RESOURCE_BIT: i32 = 64;
pub const VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_D3D12_FENCE_BIT: i32 = 8;
pub const VK_EXT_DEBUG_UTILS_EXTENSION_NAME: &CStr = c"VK_EXT_debug_utils";
pub const VK_EXT_FULL_SCREEN_EXCLUSIVE_EXTENSION_NAME: &CStr = c"VK_EXT_full_screen_exclusive";
pub const VK_EXT_METAL_SURFACE_EXTENSION_NAME: &CStr = c"VK_EXT_metal_surface";
pub const VK_EXT_SHADER_DEMOTE_TO_HELPER_INVOCATION_EXTENSION_NAME: &CStr = c"VK_EXT_shader_demote_to_helper_invocation";
pub const VK_EXT_SWAPCHAIN_COLOR_SPACE_EXTENSION_NAME: &CStr = c"VK_EXT_swapchain_colorspace";
pub const VK_FILTER_LINEAR: i32 = 1;
pub const VK_FILTER_NEAREST: i32 = 0;
pub const VK_FORMAT_A2B10G10R10_UINT_PACK32: i32 = 68;
pub const VK_FORMAT_A2B10G10R10_UNORM_PACK32: i32 = 64;
pub const VK_FORMAT_B10G11R11_UFLOAT_PACK32: i32 = 122;
pub const VK_FORMAT_B8G8R8A8_UNORM: i32 = 44;
pub const VK_FORMAT_BC1_RGBA_SRGB_BLOCK: i32 = 134;
pub const VK_FORMAT_BC1_RGBA_UNORM_BLOCK: i32 = 133;
pub const VK_FORMAT_BC3_SRGB_BLOCK: i32 = 138;
pub const VK_FORMAT_BC3_UNORM_BLOCK: i32 = 137;
pub const VK_FORMAT_D32_SFLOAT: i32 = 126;
pub const VK_FORMAT_E5B9G9R9_UFLOAT_PACK32: i32 = 123;
pub const VK_FORMAT_FEATURE_COLOR_ATTACHMENT_BIT: i32 = 128;
pub const VK_FORMAT_FEATURE_DEPTH_STENCIL_ATTACHMENT_BIT: i32 = 512;
pub const VK_FORMAT_FEATURE_SAMPLED_IMAGE_BIT: i32 = 1;
pub const VK_FORMAT_FEATURE_STORAGE_IMAGE_BIT: i32 = 2;
pub const VK_FORMAT_R16G16B16A16_SFLOAT: i32 = 97;
pub const VK_FORMAT_R16G16B16A16_SINT: i32 = 96;
pub const VK_FORMAT_R16G16B16A16_SNORM: i32 = 92;
pub const VK_FORMAT_R16G16B16A16_UINT: i32 = 95;
pub const VK_FORMAT_R16G16B16A16_UNORM: i32 = 91;
pub const VK_FORMAT_R16G16_SFLOAT: i32 = 83;
pub const VK_FORMAT_R16G16_SINT: i32 = 82;
pub const VK_FORMAT_R16G16_SNORM: i32 = 78;
pub const VK_FORMAT_R16G16_UINT: i32 = 81;
pub const VK_FORMAT_R16G16_UNORM: i32 = 77;
pub const VK_FORMAT_R16_SFLOAT: i32 = 76;
pub const VK_FORMAT_R16_SINT: i32 = 75;
pub const VK_FORMAT_R16_SNORM: i32 = 71;
pub const VK_FORMAT_R16_UINT: i32 = 74;
pub const VK_FORMAT_R16_UNORM: i32 = 70;
pub const VK_FORMAT_R32G32B32A32_SFLOAT: i32 = 109;
pub const VK_FORMAT_R32G32B32A32_SINT: i32 = 108;
pub const VK_FORMAT_R32G32B32A32_UINT: i32 = 107;
pub const VK_FORMAT_R32G32B32_SFLOAT: i32 = 106;
pub const VK_FORMAT_R32G32B32_SINT: i32 = 105;
pub const VK_FORMAT_R32G32B32_UINT: i32 = 104;
pub const VK_FORMAT_R32G32_SFLOAT: i32 = 103;
pub const VK_FORMAT_R32G32_SINT: i32 = 102;
pub const VK_FORMAT_R32G32_UINT: i32 = 101;
pub const VK_FORMAT_R32_SFLOAT: i32 = 100;
pub const VK_FORMAT_R32_SINT: i32 = 99;
pub const VK_FORMAT_R32_UINT: i32 = 98;
pub const VK_FORMAT_R8G8B8A8_SINT: i32 = 42;
pub const VK_FORMAT_R8G8B8A8_SNORM: i32 = 38;
pub const VK_FORMAT_R8G8B8A8_SRGB: i32 = 43;
pub const VK_FORMAT_R8G8B8A8_UINT: i32 = 41;
pub const VK_FORMAT_R8G8B8A8_UNORM: i32 = 37;
pub const VK_FORMAT_R8G8_SINT: i32 = 21;
pub const VK_FORMAT_R8G8_SNORM: i32 = 17;
pub const VK_FORMAT_R8G8_UINT: i32 = 20;
pub const VK_FORMAT_R8G8_UNORM: i32 = 16;
pub const VK_FORMAT_R8_SINT: i32 = 14;
pub const VK_FORMAT_R8_SNORM: i32 = 10;
pub const VK_FORMAT_R8_UINT: i32 = 13;
pub const VK_FORMAT_R8_UNORM: i32 = 9;
pub const VK_FRONT_FACE_COUNTER_CLOCKWISE: i32 = 0;
pub const VK_FULL_SCREEN_EXCLUSIVE_ALLOWED_EXT: i32 = 1;
pub const VK_FULL_SCREEN_EXCLUSIVE_DISALLOWED_EXT: i32 = 2;
pub const VK_GEOMETRY_INSTANCE_TRIANGLE_FACING_CULL_DISABLE_BIT_KHR: i32 = 1;
pub const VK_GEOMETRY_NO_DUPLICATE_ANY_HIT_INVOCATION_BIT_KHR: i32 = 2;
pub const VK_GEOMETRY_OPAQUE_BIT_KHR: i32 = 1;
pub const VK_GEOMETRY_TYPE_INSTANCES_KHR: i32 = 2;
pub const VK_GEOMETRY_TYPE_TRIANGLES_KHR: i32 = 0;
pub const VK_IMAGE_ASPECT_COLOR_BIT: i32 = 1;
pub const VK_IMAGE_ASPECT_DEPTH_BIT: i32 = 2;
pub const VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL: i32 = 2;
pub const VK_IMAGE_LAYOUT_GENERAL: i32 = 1;
pub const VK_IMAGE_LAYOUT_PRESENT_SRC_KHR: i32 = 1000001002;
pub const VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL: i32 = 5;
pub const VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL: i32 = 7;
pub const VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL: i32 = 6;
pub const VK_IMAGE_LAYOUT_UNDEFINED: i32 = 0;
pub const VK_IMAGE_TYPE_2D: i32 = 1;
pub const VK_IMAGE_TYPE_3D: i32 = 2;
pub const VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT: i32 = 16;
pub const VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT: i32 = 32;
pub const VK_IMAGE_USAGE_SAMPLED_BIT: i32 = 4;
pub const VK_IMAGE_USAGE_STORAGE_BIT: i32 = 8;
pub const VK_IMAGE_USAGE_TRANSFER_DST_BIT: i32 = 2;
pub const VK_IMAGE_USAGE_TRANSFER_SRC_BIT: i32 = 1;
pub const VK_IMAGE_VIEW_TYPE_2D: i32 = 1;
pub const VK_IMAGE_VIEW_TYPE_3D: i32 = 2;
pub const VK_INDEX_TYPE_NONE_KHR: i32 = 1000165000;
pub const VK_INDEX_TYPE_UINT32: i32 = 1;
pub const VK_INSTANCE_CREATE_ENUMERATE_PORTABILITY_BIT_KHR: i32 = 1;
pub const VK_KHR_ACCELERATION_STRUCTURE_EXTENSION_NAME: &CStr = c"VK_KHR_acceleration_structure";
pub const VK_KHR_ANDROID_SURFACE_EXTENSION_NAME: &CStr = c"VK_KHR_android_surface";
pub const VK_KHR_DEFERRED_HOST_OPERATIONS_EXTENSION_NAME: &CStr = c"VK_KHR_deferred_host_operations";
pub const VK_KHR_DYNAMIC_RENDERING_EXTENSION_NAME: &CStr = c"VK_KHR_dynamic_rendering";
pub const VK_KHR_EXTERNAL_MEMORY_WIN32_EXTENSION_NAME: &CStr = c"VK_KHR_external_memory_win32";
pub const VK_KHR_EXTERNAL_SEMAPHORE_WIN32_EXTENSION_NAME: &CStr = c"VK_KHR_external_semaphore_win32";
pub const VK_KHR_GET_SURFACE_CAPABILITIES_2_EXTENSION_NAME: &CStr = c"VK_KHR_get_surface_capabilities2";
pub const VK_KHR_PORTABILITY_ENUMERATION_EXTENSION_NAME: &CStr = c"VK_KHR_portability_enumeration";
pub const VK_KHR_RAY_QUERY_EXTENSION_NAME: &CStr = c"VK_KHR_ray_query";
pub const VK_KHR_SURFACE_EXTENSION_NAME: &CStr = c"VK_KHR_surface";
pub const VK_KHR_SWAPCHAIN_EXTENSION_NAME: &CStr = c"VK_KHR_swapchain";
pub const VK_KHR_SYNCHRONIZATION_2_EXTENSION_NAME: &CStr = c"VK_KHR_synchronization2";
pub const VK_KHR_WAYLAND_SURFACE_EXTENSION_NAME: &CStr = c"VK_KHR_wayland_surface";
pub const VK_KHR_WIN32_SURFACE_EXTENSION_NAME: &CStr = c"VK_KHR_win32_surface";
pub const VK_KHR_XCB_SURFACE_EXTENSION_NAME: &CStr = c"VK_KHR_xcb_surface";
pub const VK_KHR_XLIB_SURFACE_EXTENSION_NAME: &CStr = c"VK_KHR_xlib_surface";
pub const VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT: i32 = 2;
pub const VK_MEMORY_HEAP_DEVICE_LOCAL_BIT: i32 = 1;
pub const VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT: i32 = 1;
pub const VK_MEMORY_PROPERTY_HOST_CACHED_BIT: i32 = 8;
pub const VK_MEMORY_PROPERTY_HOST_COHERENT_BIT: i32 = 4;
pub const VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT: i32 = 2;
pub const VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU: i32 = 2;
pub const VK_PIPELINE_BIND_POINT_COMPUTE: i32 = 1;
pub const VK_PIPELINE_BIND_POINT_GRAPHICS: i32 = 0;
pub const VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT: u64 = 0x00010000;
pub const VK_PRESENT_MODE_FIFO_KHR: i32 = 2;
pub const VK_PRESENT_MODE_IMMEDIATE_KHR: i32 = 0;
pub const VK_PRESENT_MODE_MAILBOX_KHR: i32 = 1;
pub const VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST: i32 = 3;
pub const VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP: i32 = 4;
pub const VK_QUERY_RESULT_64_BIT: i32 = 1;
pub const VK_QUERY_TYPE_ACCELERATION_STRUCTURE_COMPACTED_SIZE_KHR: i32 = 1000150000;
pub const VK_QUERY_TYPE_TIMESTAMP: i32 = 2;
pub const VK_QUEUE_FAMILY_EXTERNAL: u32 = !1;
pub const VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE: i32 = 2;
pub const VK_SAMPLER_ADDRESS_MODE_REPEAT: i32 = 0;
pub const VK_SAMPLER_MIPMAP_MODE_LINEAR: i32 = 1;
pub const VK_SAMPLER_MIPMAP_MODE_NEAREST: i32 = 0;
pub const VK_SEMAPHORE_TYPE_TIMELINE: i32 = 1;
pub const VK_SHADER_STAGE_ALL: i32 = 2147483647;
pub const VK_SHADER_STAGE_COMPUTE_BIT: i32 = 32;
pub const VK_SHADER_STAGE_FRAGMENT_BIT: i32 = 16;
pub const VK_SHADER_STAGE_VERTEX_BIT: i32 = 1;
pub const VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR: i32 = 1000150000;
pub const VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR: i32 = 1000150020;
pub const VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CREATE_INFO_KHR: i32 = 1000150017;
pub const VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_DEVICE_ADDRESS_INFO_KHR: i32 = 1000150002;
pub const VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_AABBS_DATA_KHR: i32 = 1000150003;
pub const VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_INSTANCES_DATA_KHR: i32 = 1000150004;
pub const VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_KHR: i32 = 1000150006;
pub const VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR: i32 = 1000150005;
pub const VK_STRUCTURE_TYPE_ANDROID_SURFACE_CREATE_INFO_KHR: i32 = 1000008000;
pub const VK_STRUCTURE_TYPE_ANTI_LAG_DATA_AMD: i32 = 1000476001;
pub const VK_STRUCTURE_TYPE_ANTI_LAG_PRESENTATION_INFO_AMD: i32 = 1000476002;
pub const VK_STRUCTURE_TYPE_APPLICATION_INFO: i32 = 0;
pub const VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO: i32 = 12;
pub const VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO: i32 = 1000244001;
pub const VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER_2: i32 = 1000314001;
pub const VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO: i32 = 40;
pub const VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO: i32 = 42;
pub const VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_INFO: i32 = 41;
pub const VK_STRUCTURE_TYPE_COMMAND_BUFFER_SUBMIT_INFO: i32 = 1000314006;
pub const VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO: i32 = 39;
pub const VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO: i32 = 29;
pub const VK_STRUCTURE_TYPE_COPY_ACCELERATION_STRUCTURE_INFO_KHR: i32 = 1000150010;
pub const VK_STRUCTURE_TYPE_COPY_DESCRIPTOR_SET: i32 = 36;
pub const VK_STRUCTURE_TYPE_DEBUG_UTILS_LABEL_EXT: i32 = 1000128002;
pub const VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CALLBACK_DATA_EXT: i32 = 1000128003;
pub const VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT: i32 = 1000128004;
pub const VK_STRUCTURE_TYPE_DEBUG_UTILS_OBJECT_NAME_INFO_EXT: i32 = 1000128000;
pub const VK_STRUCTURE_TYPE_DEPENDENCY_INFO: i32 = 1000314003;
pub const VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO: i32 = 33;
pub const VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO: i32 = 34;
pub const VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO: i32 = 1000161000;
pub const VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO: i32 = 32;
pub const VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO: i32 = 3;
pub const VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO: i32 = 2;
pub const VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO: i32 = 1000072001;
pub const VK_STRUCTURE_TYPE_FENCE_CREATE_INFO: i32 = 8;
pub const VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO: i32 = 28;
pub const VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO: i32 = 14;
pub const VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER_2: i32 = 1000314002;
pub const VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO: i32 = 15;
pub const VK_STRUCTURE_TYPE_IMPORT_MEMORY_WIN32_HANDLE_INFO_KHR: i32 = 1000073000;
pub const VK_STRUCTURE_TYPE_IMPORT_SEMAPHORE_WIN32_HANDLE_INFO_KHR: i32 = 1000078000;
pub const VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO: i32 = 1;
pub const VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO: i32 = 1000060000;
pub const VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO: i32 = 5;
pub const VK_STRUCTURE_TYPE_MEMORY_BARRIER_2: i32 = 1000314000;
pub const VK_STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO: i32 = 1000127001;
pub const VK_STRUCTURE_TYPE_MEMORY_WIN32_HANDLE_PROPERTIES_KHR: i32 = 1000073002;
pub const VK_STRUCTURE_TYPE_METAL_SURFACE_CREATE_INFO_EXT: i32 = 1000217000;
pub const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_FEATURES_KHR: i32 = 1000150013;
pub const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ANTI_LAG_FEATURES_AMD: i32 = 1000476000;
pub const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_FEATURES: i32 = 1000044003;
pub const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2: i32 = 1000059000;
pub const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2: i32 = 1000059001;
pub const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_QUERY_FEATURES_KHR: i32 = 1000348013;
pub const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_DEMOTE_TO_HELPER_INVOCATION_FEATURES: i32 = 1000276000;
pub const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SYNCHRONIZATION_2_FEATURES: i32 = 1000314007;
pub const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES: i32 = 49;
pub const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_PROPERTIES: i32 = 50;
pub const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES: i32 = 51;
pub const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_PROPERTIES: i32 = 52;
pub const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES: i32 = 53;
pub const VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO: i32 = 17;
pub const VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO: i32 = 26;
pub const VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO: i32 = 25;
pub const VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO: i32 = 27;
pub const VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO: i32 = 20;
pub const VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO: i32 = 30;
pub const VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO: i32 = 24;
pub const VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO: i32 = 23;
pub const VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO: i32 = 1000044002;
pub const VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO: i32 = 18;
pub const VK_STRUCTURE_TYPE_PIPELINE_TESSELLATION_STATE_CREATE_INFO: i32 = 21;
pub const VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO: i32 = 19;
pub const VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO: i32 = 22;
pub const VK_STRUCTURE_TYPE_PRESENT_INFO_KHR: i32 = 1000001001;
pub const VK_STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO: i32 = 11;
pub const VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO: i32 = 1000044001;
pub const VK_STRUCTURE_TYPE_RENDERING_INFO: i32 = 1000044000;
pub const VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO: i32 = 31;
pub const VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO: i32 = 9;
pub const VK_STRUCTURE_TYPE_SEMAPHORE_SUBMIT_INFO: i32 = 1000314005;
pub const VK_STRUCTURE_TYPE_SEMAPHORE_TYPE_CREATE_INFO: i32 = 1000207002;
pub const VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO: i32 = 16;
pub const VK_STRUCTURE_TYPE_SUBMIT_INFO_2: i32 = 1000314004;
pub const VK_STRUCTURE_TYPE_SURFACE_FULL_SCREEN_EXCLUSIVE_INFO_EXT: i32 = 1000255000;
pub const VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR: i32 = 1000001000;
pub const VK_STRUCTURE_TYPE_WAYLAND_SURFACE_CREATE_INFO_KHR: i32 = 1000006000;
pub const VK_STRUCTURE_TYPE_WIN32_SURFACE_CREATE_INFO_KHR: i32 = 1000009000;
pub const VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET: i32 = 35;
pub const VK_STRUCTURE_TYPE_XCB_SURFACE_CREATE_INFO_KHR: i32 = 1000005000;
pub const VK_STRUCTURE_TYPE_XLIB_SURFACE_CREATE_INFO_KHR: i32 = 1000004000;
pub const VK_SUBOPTIMAL_KHR: i32 = 1000001003;
pub const VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR: i32 = 1;
pub type VkAccelerationStructureBuildTypeKHR = i32;
pub type VkAccelerationStructureCreateFlagsKHR = u32;
pub type VkAccelerationStructureKHR = u64;
pub type VkAccelerationStructureTypeKHR = i32;
pub type VkAccessFlags2 = u64;
pub type VkAndroidSurfaceCreateFlagsKHR = u32;
pub type VkAntiLagModeAMD = i32;
pub type VkAntiLagStageAMD = i32;
pub type VkAttachmentLoadOp = i32;
pub type VkAttachmentStoreOp = i32;
pub type VkBlendFactor = i32;
pub type VkBlendOp = i32;
pub type VkBorderColor = i32;
pub type VkBuffer = u64;
pub type VkBufferCreateFlags = u32;
pub type VkBufferUsageFlags = u32;
pub type VkBufferView = u64;
pub type VkBuildAccelerationStructureFlagsKHR = u32;
pub type VkBuildAccelerationStructureModeKHR = i32;
pub type VkColorComponentFlags = u32;
pub type VkColorSpaceKHR = i32;
pub type VkCommandBuffer = usize;
pub type VkCommandBufferLevel = i32;
pub type VkCommandBufferUsageFlags = u32;
pub type VkCommandPool = u64;
pub type VkCommandPoolCreateFlags = u32;
pub type VkCommandPoolResetFlags = u32;
pub type VkCompareOp = i32;
pub type VkComponentSwizzle = i32;
pub type VkCompositeAlphaFlagBitsKHR = i32;
pub type VkCompositeAlphaFlagsKHR = u32;
pub type VkCopyAccelerationStructureModeKHR = i32;
pub type VkCullModeFlags = u32;
pub type VkDebugUtilsMessageSeverityFlagsEXT = u32;
pub type VkDebugUtilsMessageTypeFlagsEXT = u32;
pub type VkDebugUtilsMessengerCallbackDataFlagsEXT = u32;
pub type VkDebugUtilsMessengerCreateFlagsEXT = u32;
pub type VkDebugUtilsMessengerEXT = u64;
pub type VkDependencyFlags = u32;
pub type VkDescriptorBindingFlags = u32;
pub type VkDescriptorPool = u64;
pub type VkDescriptorPoolCreateFlags = u32;
pub type VkDescriptorPoolResetFlags = u32;
pub type VkDescriptorSet = u64;
pub type VkDescriptorSetLayout = u64;
pub type VkDescriptorSetLayoutCreateFlags = u32;
pub type VkDescriptorType = i32;
pub type VkDevice = usize;
pub type VkDeviceCreateFlags = u32;
pub type VkDeviceMemory = u64;
pub type VkDeviceQueueCreateFlags = u32;
pub type VkDriverId = i32;
pub type VkDynamicState = i32;
pub type VkExternalMemoryHandleTypeFlagBits = i32;
pub type VkExternalMemoryHandleTypeFlags = u32;
pub type VkExternalSemaphoreHandleTypeFlagBits = i32;
pub type VkFence = u64;
pub type VkFenceCreateFlags = u32;
pub type VkFilter = i32;
pub type VkFormat = i32;
pub type VkFormatFeatureFlags = u32;
pub type VkFramebuffer = u64;
pub type VkFrontFace = i32;
pub type VkFullScreenExclusiveEXT = i32;
pub type VkGeometryFlagsKHR = u32;
pub type VkGeometryInstanceFlagsKHR = u32;
pub type VkGeometryTypeKHR = i32;
pub type VkImage = u64;
pub type VkImageAspectFlags = u32;
pub type VkImageCreateFlags = u32;
pub type VkImageLayout = i32;
pub type VkImageTiling = i32;
pub type VkImageType = i32;
pub type VkImageUsageFlags = u32;
pub type VkImageView = u64;
pub type VkImageViewCreateFlags = u32;
pub type VkImageViewType = i32;
pub type VkIndexType = i32;
pub type VkInstance = usize;
pub type VkInstanceCreateFlags = u32;
pub type VkLogicOp = i32;
pub type VkMemoryAllocateFlags = u32;
pub type VkMemoryHeapFlags = u32;
pub type VkMemoryMapFlags = u32;
pub type VkMemoryPropertyFlags = u32;
pub type VkMetalSurfaceCreateFlagsEXT = u32;
pub type VkObjectType = i32;
pub type VkPhysicalDevice = usize;
pub type VkPhysicalDeviceType = i32;
pub type VkPipeline = u64;
pub type VkPipelineBindPoint = i32;
pub type VkPipelineCache = u64;
pub type VkPipelineCacheCreateFlags = u32;
pub type VkPipelineColorBlendStateCreateFlags = u32;
pub type VkPipelineCreateFlags = u32;
pub type VkPipelineDepthStencilStateCreateFlags = u32;
pub type VkPipelineDynamicStateCreateFlags = u32;
pub type VkPipelineInputAssemblyStateCreateFlags = u32;
pub type VkPipelineLayout = u64;
pub type VkPipelineLayoutCreateFlags = u32;
pub type VkPipelineMultisampleStateCreateFlags = u32;
pub type VkPipelineRasterizationStateCreateFlags = u32;
pub type VkPipelineShaderStageCreateFlags = u32;
pub type VkPipelineStageFlags2 = u64;
pub type VkPipelineTessellationStateCreateFlags = u32;
pub type VkPipelineVertexInputStateCreateFlags = u32;
pub type VkPipelineViewportStateCreateFlags = u32;
pub type VkPointClippingBehavior = i32;
pub type VkPolygonMode = i32;
pub type VkPresentModeKHR = i32;
pub type VkPrimitiveTopology = i32;
pub type VkQueryControlFlags = u32;
pub type VkQueryPipelineStatisticFlags = u32;
pub type VkQueryPool = u64;
pub type VkQueryPoolCreateFlags = u32;
pub type VkQueryResultFlags = u32;
pub type VkQueryType = i32;
pub type VkQueue = usize;
pub type VkQueueFlags = u32;
pub type VkRenderPass = u64;
pub type VkRenderingFlags = u32;
pub type VkResolveModeFlagBits = i32;
pub type VkResolveModeFlags = u32;
pub type VkResult = i32;
pub type VkSampleCountFlagBits = i32;
pub type VkSampleCountFlags = u32;
pub type VkSampler = u64;
pub type VkSamplerAddressMode = i32;
pub type VkSamplerCreateFlags = u32;
pub type VkSamplerMipmapMode = i32;
pub type VkSemaphore = u64;
pub type VkSemaphoreCreateFlags = u32;
pub type VkSemaphoreImportFlags = u32;
pub type VkSemaphoreType = i32;
pub type VkShaderFloatControlsIndependence = i32;
pub type VkShaderModule = u64;
pub type VkShaderModuleCreateFlags = u32;
pub type VkShaderStageFlagBits = i32;
pub type VkShaderStageFlags = u32;
pub type VkSharingMode = i32;
pub type VkStencilOp = i32;
pub type VkStructureType = i32;
pub type VkSubgroupFeatureFlags = u32;
pub type VkSubmitFlags = u32;
pub type VkSurfaceKHR = u64;
pub type VkSurfaceTransformFlagBitsKHR = i32;
pub type VkSurfaceTransformFlagsKHR = u32;
pub type VkSwapchainCreateFlagsKHR = u32;
pub type VkSwapchainKHR = u64;
pub type VkVertexInputRate = i32;
pub type VkWaylandSurfaceCreateFlagsKHR = u32;
pub type VkWin32SurfaceCreateFlagsKHR = u32;
pub type VkXcbSurfaceCreateFlagsKHR = u32;
pub type VkXlibSurfaceCreateFlagsKHR = u32;
#[repr(C)] #[derive(Clone, Copy)] pub struct VkAccelerationStructureBuildGeometryInfoKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub type_: VkAccelerationStructureTypeKHR, pub flags: VkBuildAccelerationStructureFlagsKHR, pub mode: VkBuildAccelerationStructureModeKHR, pub srcAccelerationStructure: VkAccelerationStructureKHR, pub dstAccelerationStructure: VkAccelerationStructureKHR, pub geometryCount: u32, pub pGeometries: *const VkAccelerationStructureGeometryKHR, pub ppGeometries: *const *const VkAccelerationStructureGeometryKHR, pub scratchData: VkDeviceOrHostAddressKHR }
impl Default for VkAccelerationStructureBuildGeometryInfoKHR { fn default() -> Self { VkAccelerationStructureBuildGeometryInfoKHR { sType: VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkAccelerationStructureBuildRangeInfoKHR { pub primitiveCount: u32, pub primitiveOffset: u32, pub firstVertex: u32, pub transformOffset: u32 }
impl Default for VkAccelerationStructureBuildRangeInfoKHR { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkAccelerationStructureBuildSizesInfoKHR { pub sType: VkStructureType, pub pNext: *mut c_void, pub accelerationStructureSize: u64, pub updateScratchSize: u64, pub buildScratchSize: u64 }
impl Default for VkAccelerationStructureBuildSizesInfoKHR { fn default() -> Self { VkAccelerationStructureBuildSizesInfoKHR { sType: VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkAccelerationStructureCreateInfoKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub createFlags: VkAccelerationStructureCreateFlagsKHR, pub buffer: VkBuffer, pub offset: u64, pub size: u64, pub type_: VkAccelerationStructureTypeKHR, pub deviceAddress: u64 }
impl Default for VkAccelerationStructureCreateInfoKHR { fn default() -> Self { VkAccelerationStructureCreateInfoKHR { sType: VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CREATE_INFO_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkAccelerationStructureDeviceAddressInfoKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub accelerationStructure: VkAccelerationStructureKHR }
impl Default for VkAccelerationStructureDeviceAddressInfoKHR { fn default() -> Self { VkAccelerationStructureDeviceAddressInfoKHR { sType: VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_DEVICE_ADDRESS_INFO_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkAccelerationStructureGeometryAabbsDataKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub data: VkDeviceOrHostAddressConstKHR, pub stride: u64 }
impl Default for VkAccelerationStructureGeometryAabbsDataKHR { fn default() -> Self { VkAccelerationStructureGeometryAabbsDataKHR { sType: VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_AABBS_DATA_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkAccelerationStructureGeometryInstancesDataKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub arrayOfPointers: u32, pub data: VkDeviceOrHostAddressConstKHR }
impl Default for VkAccelerationStructureGeometryInstancesDataKHR { fn default() -> Self { VkAccelerationStructureGeometryInstancesDataKHR { sType: VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_INSTANCES_DATA_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkAccelerationStructureGeometryKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub geometryType: VkGeometryTypeKHR, pub geometry: VkAccelerationStructureGeometryDataKHR, pub flags: VkGeometryFlagsKHR }
impl Default for VkAccelerationStructureGeometryKHR { fn default() -> Self { VkAccelerationStructureGeometryKHR { sType: VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkAccelerationStructureGeometryTrianglesDataKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub vertexFormat: VkFormat, pub vertexData: VkDeviceOrHostAddressConstKHR, pub vertexStride: u64, pub maxVertex: u32, pub indexType: VkIndexType, pub indexData: VkDeviceOrHostAddressConstKHR, pub transformData: VkDeviceOrHostAddressConstKHR }
impl Default for VkAccelerationStructureGeometryTrianglesDataKHR { fn default() -> Self { VkAccelerationStructureGeometryTrianglesDataKHR { sType: VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkAccelerationStructureInstanceKHR { pub transform: VkTransformMatrixKHR, pub instanceCustomIndex_mask: u32, pub instanceShaderBindingTableRecordOffset_flags: u32, pub accelerationStructureReference: u64 }
impl Default for VkAccelerationStructureInstanceKHR { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkAllocationCallbacks { pub pUserData: *mut c_void, pub pfnAllocation: *const c_void, pub pfnReallocation: *const c_void, pub pfnFree: *const c_void, pub pfnInternalAllocation: *const c_void, pub pfnInternalFree: *const c_void }
impl Default for VkAllocationCallbacks { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkAndroidSurfaceCreateInfoKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkAndroidSurfaceCreateFlagsKHR, pub window: *mut c_void }
impl Default for VkAndroidSurfaceCreateInfoKHR { fn default() -> Self { VkAndroidSurfaceCreateInfoKHR { sType: VK_STRUCTURE_TYPE_ANDROID_SURFACE_CREATE_INFO_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkAntiLagDataAMD { pub sType: VkStructureType, pub pNext: *const c_void, pub mode: VkAntiLagModeAMD, pub maxFPS: u32, pub pPresentationInfo: *const VkAntiLagPresentationInfoAMD }
impl Default for VkAntiLagDataAMD { fn default() -> Self { VkAntiLagDataAMD { sType: VK_STRUCTURE_TYPE_ANTI_LAG_DATA_AMD, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkAntiLagPresentationInfoAMD { pub sType: VkStructureType, pub pNext: *mut c_void, pub stage: VkAntiLagStageAMD, pub frameIndex: u64 }
impl Default for VkAntiLagPresentationInfoAMD { fn default() -> Self { VkAntiLagPresentationInfoAMD { sType: VK_STRUCTURE_TYPE_ANTI_LAG_PRESENTATION_INFO_AMD, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkApplicationInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub pApplicationName: *const c_char, pub applicationVersion: u32, pub pEngineName: *const c_char, pub engineVersion: u32, pub apiVersion: u32 }
impl Default for VkApplicationInfo { fn default() -> Self { VkApplicationInfo { sType: VK_STRUCTURE_TYPE_APPLICATION_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkBufferCopy { pub srcOffset: u64, pub dstOffset: u64, pub size: u64 }
impl Default for VkBufferCopy { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkBufferCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkBufferCreateFlags, pub size: u64, pub usage: VkBufferUsageFlags, pub sharingMode: VkSharingMode, pub queueFamilyIndexCount: u32, pub pQueueFamilyIndices: *const u32 }
impl Default for VkBufferCreateInfo { fn default() -> Self { VkBufferCreateInfo { sType: VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkBufferDeviceAddressInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub buffer: VkBuffer }
impl Default for VkBufferDeviceAddressInfo { fn default() -> Self { VkBufferDeviceAddressInfo { sType: VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkBufferImageCopy { pub bufferOffset: u64, pub bufferRowLength: u32, pub bufferImageHeight: u32, pub imageSubresource: VkImageSubresourceLayers, pub imageOffset: VkOffset3D, pub imageExtent: VkExtent3D }
impl Default for VkBufferImageCopy { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkBufferMemoryBarrier2 { pub sType: VkStructureType, pub pNext: *const c_void, pub srcStageMask: VkPipelineStageFlags2, pub srcAccessMask: VkAccessFlags2, pub dstStageMask: VkPipelineStageFlags2, pub dstAccessMask: VkAccessFlags2, pub srcQueueFamilyIndex: u32, pub dstQueueFamilyIndex: u32, pub buffer: VkBuffer, pub offset: u64, pub size: u64 }
impl Default for VkBufferMemoryBarrier2 { fn default() -> Self { VkBufferMemoryBarrier2 { sType: VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER_2, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkClearDepthStencilValue { pub depth: f32, pub stencil: u32 }
impl Default for VkClearDepthStencilValue { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkCommandBufferAllocateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub commandPool: VkCommandPool, pub level: VkCommandBufferLevel, pub commandBufferCount: u32 }
impl Default for VkCommandBufferAllocateInfo { fn default() -> Self { VkCommandBufferAllocateInfo { sType: VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkCommandBufferBeginInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkCommandBufferUsageFlags, pub pInheritanceInfo: *const VkCommandBufferInheritanceInfo }
impl Default for VkCommandBufferBeginInfo { fn default() -> Self { VkCommandBufferBeginInfo { sType: VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkCommandBufferInheritanceInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub renderPass: VkRenderPass, pub subpass: u32, pub framebuffer: VkFramebuffer, pub occlusionQueryEnable: u32, pub queryFlags: VkQueryControlFlags, pub pipelineStatistics: VkQueryPipelineStatisticFlags }
impl Default for VkCommandBufferInheritanceInfo { fn default() -> Self { VkCommandBufferInheritanceInfo { sType: VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkCommandBufferSubmitInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub commandBuffer: VkCommandBuffer, pub deviceMask: u32 }
impl Default for VkCommandBufferSubmitInfo { fn default() -> Self { VkCommandBufferSubmitInfo { sType: VK_STRUCTURE_TYPE_COMMAND_BUFFER_SUBMIT_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkCommandPoolCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkCommandPoolCreateFlags, pub queueFamilyIndex: u32 }
impl Default for VkCommandPoolCreateInfo { fn default() -> Self { VkCommandPoolCreateInfo { sType: VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkComponentMapping { pub r: VkComponentSwizzle, pub g: VkComponentSwizzle, pub b: VkComponentSwizzle, pub a: VkComponentSwizzle }
impl Default for VkComponentMapping { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkComputePipelineCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkPipelineCreateFlags, pub stage: VkPipelineShaderStageCreateInfo, pub layout: VkPipelineLayout, pub basePipelineHandle: VkPipeline, pub basePipelineIndex: i32 }
impl Default for VkComputePipelineCreateInfo { fn default() -> Self { VkComputePipelineCreateInfo { sType: VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkConformanceVersion { pub major: u8, pub minor: u8, pub subminor: u8, pub patch: u8 }
impl Default for VkConformanceVersion { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkCopyAccelerationStructureInfoKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub src: VkAccelerationStructureKHR, pub dst: VkAccelerationStructureKHR, pub mode: VkCopyAccelerationStructureModeKHR }
impl Default for VkCopyAccelerationStructureInfoKHR { fn default() -> Self { VkCopyAccelerationStructureInfoKHR { sType: VK_STRUCTURE_TYPE_COPY_ACCELERATION_STRUCTURE_INFO_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkCopyDescriptorSet { pub sType: VkStructureType, pub pNext: *const c_void, pub srcSet: VkDescriptorSet, pub srcBinding: u32, pub srcArrayElement: u32, pub dstSet: VkDescriptorSet, pub dstBinding: u32, pub dstArrayElement: u32, pub descriptorCount: u32 }
impl Default for VkCopyDescriptorSet { fn default() -> Self { VkCopyDescriptorSet { sType: VK_STRUCTURE_TYPE_COPY_DESCRIPTOR_SET, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkDebugUtilsLabelEXT { pub sType: VkStructureType, pub pNext: *const c_void, pub pLabelName: *const c_char, pub color: [f32; 4] }
impl Default for VkDebugUtilsLabelEXT { fn default() -> Self { VkDebugUtilsLabelEXT { sType: VK_STRUCTURE_TYPE_DEBUG_UTILS_LABEL_EXT, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkDebugUtilsMessengerCallbackDataEXT { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkDebugUtilsMessengerCallbackDataFlagsEXT, pub pMessageIdName: *const c_char, pub messageIdNumber: i32, pub pMessage: *const c_char, pub queueLabelCount: u32, pub pQueueLabels: *const VkDebugUtilsLabelEXT, pub cmdBufLabelCount: u32, pub pCmdBufLabels: *const VkDebugUtilsLabelEXT, pub objectCount: u32, pub pObjects: *const VkDebugUtilsObjectNameInfoEXT }
impl Default for VkDebugUtilsMessengerCallbackDataEXT { fn default() -> Self { VkDebugUtilsMessengerCallbackDataEXT { sType: VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CALLBACK_DATA_EXT, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkDebugUtilsMessengerCreateInfoEXT { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkDebugUtilsMessengerCreateFlagsEXT, pub messageSeverity: VkDebugUtilsMessageSeverityFlagsEXT, pub messageType: VkDebugUtilsMessageTypeFlagsEXT, pub pfnUserCallback: *const c_void, pub pUserData: *mut c_void }
impl Default for VkDebugUtilsMessengerCreateInfoEXT { fn default() -> Self { VkDebugUtilsMessengerCreateInfoEXT { sType: VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkDebugUtilsObjectNameInfoEXT { pub sType: VkStructureType, pub pNext: *const c_void, pub objectType: VkObjectType, pub objectHandle: u64, pub pObjectName: *const c_char }
impl Default for VkDebugUtilsObjectNameInfoEXT { fn default() -> Self { VkDebugUtilsObjectNameInfoEXT { sType: VK_STRUCTURE_TYPE_DEBUG_UTILS_OBJECT_NAME_INFO_EXT, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkDependencyInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub dependencyFlags: VkDependencyFlags, pub memoryBarrierCount: u32, pub pMemoryBarriers: *const VkMemoryBarrier2, pub bufferMemoryBarrierCount: u32, pub pBufferMemoryBarriers: *const VkBufferMemoryBarrier2, pub imageMemoryBarrierCount: u32, pub pImageMemoryBarriers: *const VkImageMemoryBarrier2 }
impl Default for VkDependencyInfo { fn default() -> Self { VkDependencyInfo { sType: VK_STRUCTURE_TYPE_DEPENDENCY_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkDescriptorBufferInfo { pub buffer: VkBuffer, pub offset: u64, pub range: u64 }
impl Default for VkDescriptorBufferInfo { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkDescriptorImageInfo { pub sampler: VkSampler, pub imageView: VkImageView, pub imageLayout: VkImageLayout }
impl Default for VkDescriptorImageInfo { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkDescriptorPoolCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkDescriptorPoolCreateFlags, pub maxSets: u32, pub poolSizeCount: u32, pub pPoolSizes: *const VkDescriptorPoolSize }
impl Default for VkDescriptorPoolCreateInfo { fn default() -> Self { VkDescriptorPoolCreateInfo { sType: VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkDescriptorPoolSize { pub type_: VkDescriptorType, pub descriptorCount: u32 }
impl Default for VkDescriptorPoolSize { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkDescriptorSetAllocateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub descriptorPool: VkDescriptorPool, pub descriptorSetCount: u32, pub pSetLayouts: *const VkDescriptorSetLayout }
impl Default for VkDescriptorSetAllocateInfo { fn default() -> Self { VkDescriptorSetAllocateInfo { sType: VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkDescriptorSetLayoutBinding { pub binding: u32, pub descriptorType: VkDescriptorType, pub descriptorCount: u32, pub stageFlags: VkShaderStageFlags, pub pImmutableSamplers: *const VkSampler }
impl Default for VkDescriptorSetLayoutBinding { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkDescriptorSetLayoutBindingFlagsCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub bindingCount: u32, pub pBindingFlags: *const VkDescriptorBindingFlags }
impl Default for VkDescriptorSetLayoutBindingFlagsCreateInfo { fn default() -> Self { VkDescriptorSetLayoutBindingFlagsCreateInfo { sType: VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkDescriptorSetLayoutCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkDescriptorSetLayoutCreateFlags, pub bindingCount: u32, pub pBindings: *const VkDescriptorSetLayoutBinding }
impl Default for VkDescriptorSetLayoutCreateInfo { fn default() -> Self { VkDescriptorSetLayoutCreateInfo { sType: VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkDeviceCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkDeviceCreateFlags, pub queueCreateInfoCount: u32, pub pQueueCreateInfos: *const VkDeviceQueueCreateInfo, pub enabledLayerCount: u32, pub ppEnabledLayerNames: *const *const c_char, pub enabledExtensionCount: u32, pub ppEnabledExtensionNames: *const *const c_char, pub pEnabledFeatures: *const VkPhysicalDeviceFeatures }
impl Default for VkDeviceCreateInfo { fn default() -> Self { VkDeviceCreateInfo { sType: VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkDeviceQueueCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkDeviceQueueCreateFlags, pub queueFamilyIndex: u32, pub queueCount: u32, pub pQueuePriorities: *const f32 }
impl Default for VkDeviceQueueCreateInfo { fn default() -> Self { VkDeviceQueueCreateInfo { sType: VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkExtensionProperties { pub extensionName: [c_char; 256], pub specVersion: u32 }
impl Default for VkExtensionProperties { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkExtent2D { pub width: u32, pub height: u32 }
impl Default for VkExtent2D { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkExtent3D { pub width: u32, pub height: u32, pub depth: u32 }
impl Default for VkExtent3D { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkExternalMemoryImageCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub handleTypes: VkExternalMemoryHandleTypeFlags }
impl Default for VkExternalMemoryImageCreateInfo { fn default() -> Self { VkExternalMemoryImageCreateInfo { sType: VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkFenceCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkFenceCreateFlags }
impl Default for VkFenceCreateInfo { fn default() -> Self { VkFenceCreateInfo { sType: VK_STRUCTURE_TYPE_FENCE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkFormatProperties { pub linearTilingFeatures: VkFormatFeatureFlags, pub optimalTilingFeatures: VkFormatFeatureFlags, pub bufferFeatures: VkFormatFeatureFlags }
impl Default for VkFormatProperties { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkGraphicsPipelineCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkPipelineCreateFlags, pub stageCount: u32, pub pStages: *const VkPipelineShaderStageCreateInfo, pub pVertexInputState: *const VkPipelineVertexInputStateCreateInfo, pub pInputAssemblyState: *const VkPipelineInputAssemblyStateCreateInfo, pub pTessellationState: *const VkPipelineTessellationStateCreateInfo, pub pViewportState: *const VkPipelineViewportStateCreateInfo, pub pRasterizationState: *const VkPipelineRasterizationStateCreateInfo, pub pMultisampleState: *const VkPipelineMultisampleStateCreateInfo, pub pDepthStencilState: *const VkPipelineDepthStencilStateCreateInfo, pub pColorBlendState: *const VkPipelineColorBlendStateCreateInfo, pub pDynamicState: *const VkPipelineDynamicStateCreateInfo, pub layout: VkPipelineLayout, pub renderPass: VkRenderPass, pub subpass: u32, pub basePipelineHandle: VkPipeline, pub basePipelineIndex: i32 }
impl Default for VkGraphicsPipelineCreateInfo { fn default() -> Self { VkGraphicsPipelineCreateInfo { sType: VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkImageBlit { pub srcSubresource: VkImageSubresourceLayers, pub srcOffsets: [VkOffset3D; 2], pub dstSubresource: VkImageSubresourceLayers, pub dstOffsets: [VkOffset3D; 2] }
impl Default for VkImageBlit { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkImageCopy { pub srcSubresource: VkImageSubresourceLayers, pub srcOffset: VkOffset3D, pub dstSubresource: VkImageSubresourceLayers, pub dstOffset: VkOffset3D, pub extent: VkExtent3D }
impl Default for VkImageCopy { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkImageCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkImageCreateFlags, pub imageType: VkImageType, pub format: VkFormat, pub extent: VkExtent3D, pub mipLevels: u32, pub arrayLayers: u32, pub samples: VkSampleCountFlagBits, pub tiling: VkImageTiling, pub usage: VkImageUsageFlags, pub sharingMode: VkSharingMode, pub queueFamilyIndexCount: u32, pub pQueueFamilyIndices: *const u32, pub initialLayout: VkImageLayout }
impl Default for VkImageCreateInfo { fn default() -> Self { VkImageCreateInfo { sType: VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkImageMemoryBarrier2 { pub sType: VkStructureType, pub pNext: *const c_void, pub srcStageMask: VkPipelineStageFlags2, pub srcAccessMask: VkAccessFlags2, pub dstStageMask: VkPipelineStageFlags2, pub dstAccessMask: VkAccessFlags2, pub oldLayout: VkImageLayout, pub newLayout: VkImageLayout, pub srcQueueFamilyIndex: u32, pub dstQueueFamilyIndex: u32, pub image: VkImage, pub subresourceRange: VkImageSubresourceRange }
impl Default for VkImageMemoryBarrier2 { fn default() -> Self { VkImageMemoryBarrier2 { sType: VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER_2, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkImageSubresourceLayers { pub aspectMask: VkImageAspectFlags, pub mipLevel: u32, pub baseArrayLayer: u32, pub layerCount: u32 }
impl Default for VkImageSubresourceLayers { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkImageSubresourceRange { pub aspectMask: VkImageAspectFlags, pub baseMipLevel: u32, pub levelCount: u32, pub baseArrayLayer: u32, pub layerCount: u32 }
impl Default for VkImageSubresourceRange { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkImageViewCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkImageViewCreateFlags, pub image: VkImage, pub viewType: VkImageViewType, pub format: VkFormat, pub components: VkComponentMapping, pub subresourceRange: VkImageSubresourceRange }
impl Default for VkImageViewCreateInfo { fn default() -> Self { VkImageViewCreateInfo { sType: VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkImportMemoryWin32HandleInfoKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub handleType: VkExternalMemoryHandleTypeFlagBits, pub handle: *mut c_void, pub name: *const u16 }
impl Default for VkImportMemoryWin32HandleInfoKHR { fn default() -> Self { VkImportMemoryWin32HandleInfoKHR { sType: VK_STRUCTURE_TYPE_IMPORT_MEMORY_WIN32_HANDLE_INFO_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkImportSemaphoreWin32HandleInfoKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub semaphore: VkSemaphore, pub flags: VkSemaphoreImportFlags, pub handleType: VkExternalSemaphoreHandleTypeFlagBits, pub handle: *mut c_void, pub name: *const u16 }
impl Default for VkImportSemaphoreWin32HandleInfoKHR { fn default() -> Self { VkImportSemaphoreWin32HandleInfoKHR { sType: VK_STRUCTURE_TYPE_IMPORT_SEMAPHORE_WIN32_HANDLE_INFO_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkInstanceCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkInstanceCreateFlags, pub pApplicationInfo: *const VkApplicationInfo, pub enabledLayerCount: u32, pub ppEnabledLayerNames: *const *const c_char, pub enabledExtensionCount: u32, pub ppEnabledExtensionNames: *const *const c_char }
impl Default for VkInstanceCreateInfo { fn default() -> Self { VkInstanceCreateInfo { sType: VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkMemoryAllocateFlagsInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkMemoryAllocateFlags, pub deviceMask: u32 }
impl Default for VkMemoryAllocateFlagsInfo { fn default() -> Self { VkMemoryAllocateFlagsInfo { sType: VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkMemoryAllocateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub allocationSize: u64, pub memoryTypeIndex: u32 }
impl Default for VkMemoryAllocateInfo { fn default() -> Self { VkMemoryAllocateInfo { sType: VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkMemoryBarrier2 { pub sType: VkStructureType, pub pNext: *const c_void, pub srcStageMask: VkPipelineStageFlags2, pub srcAccessMask: VkAccessFlags2, pub dstStageMask: VkPipelineStageFlags2, pub dstAccessMask: VkAccessFlags2 }
impl Default for VkMemoryBarrier2 { fn default() -> Self { VkMemoryBarrier2 { sType: VK_STRUCTURE_TYPE_MEMORY_BARRIER_2, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkMemoryDedicatedAllocateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub image: VkImage, pub buffer: VkBuffer }
impl Default for VkMemoryDedicatedAllocateInfo { fn default() -> Self { VkMemoryDedicatedAllocateInfo { sType: VK_STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkMemoryHeap { pub size: u64, pub flags: VkMemoryHeapFlags }
impl Default for VkMemoryHeap { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkMemoryRequirements { pub size: u64, pub alignment: u64, pub memoryTypeBits: u32 }
impl Default for VkMemoryRequirements { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkMemoryType { pub propertyFlags: VkMemoryPropertyFlags, pub heapIndex: u32 }
impl Default for VkMemoryType { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkMemoryWin32HandlePropertiesKHR { pub sType: VkStructureType, pub pNext: *mut c_void, pub memoryTypeBits: u32 }
impl Default for VkMemoryWin32HandlePropertiesKHR { fn default() -> Self { VkMemoryWin32HandlePropertiesKHR { sType: VK_STRUCTURE_TYPE_MEMORY_WIN32_HANDLE_PROPERTIES_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkMetalSurfaceCreateInfoEXT { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkMetalSurfaceCreateFlagsEXT, pub pLayer: *mut c_void }
impl Default for VkMetalSurfaceCreateInfoEXT { fn default() -> Self { VkMetalSurfaceCreateInfoEXT { sType: VK_STRUCTURE_TYPE_METAL_SURFACE_CREATE_INFO_EXT, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkOffset2D { pub x: i32, pub y: i32 }
impl Default for VkOffset2D { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkOffset3D { pub x: i32, pub y: i32, pub z: i32 }
impl Default for VkOffset3D { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceAccelerationStructureFeaturesKHR { pub sType: VkStructureType, pub pNext: *mut c_void, pub accelerationStructure: u32, pub accelerationStructureCaptureReplay: u32, pub accelerationStructureIndirectBuild: u32, pub accelerationStructureHostCommands: u32, pub descriptorBindingAccelerationStructureUpdateAfterBind: u32 }
impl Default for VkPhysicalDeviceAccelerationStructureFeaturesKHR { fn default() -> Self { VkPhysicalDeviceAccelerationStructureFeaturesKHR { sType: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_FEATURES_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceAntiLagFeaturesAMD { pub sType: VkStructureType, pub pNext: *mut c_void, pub antiLag: u32 }
impl Default for VkPhysicalDeviceAntiLagFeaturesAMD { fn default() -> Self { VkPhysicalDeviceAntiLagFeaturesAMD { sType: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ANTI_LAG_FEATURES_AMD, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceDynamicRenderingFeatures { pub sType: VkStructureType, pub pNext: *mut c_void, pub dynamicRendering: u32 }
impl Default for VkPhysicalDeviceDynamicRenderingFeatures { fn default() -> Self { VkPhysicalDeviceDynamicRenderingFeatures { sType: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_FEATURES, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceFeatures { pub robustBufferAccess: u32, pub fullDrawIndexUint32: u32, pub imageCubeArray: u32, pub independentBlend: u32, pub geometryShader: u32, pub tessellationShader: u32, pub sampleRateShading: u32, pub dualSrcBlend: u32, pub logicOp: u32, pub multiDrawIndirect: u32, pub drawIndirectFirstInstance: u32, pub depthClamp: u32, pub depthBiasClamp: u32, pub fillModeNonSolid: u32, pub depthBounds: u32, pub wideLines: u32, pub largePoints: u32, pub alphaToOne: u32, pub multiViewport: u32, pub samplerAnisotropy: u32, pub textureCompressionETC2: u32, pub textureCompressionASTC_LDR: u32, pub textureCompressionBC: u32, pub occlusionQueryPrecise: u32, pub pipelineStatisticsQuery: u32, pub vertexPipelineStoresAndAtomics: u32, pub fragmentStoresAndAtomics: u32, pub shaderTessellationAndGeometryPointSize: u32, pub shaderImageGatherExtended: u32, pub shaderStorageImageExtendedFormats: u32, pub shaderStorageImageMultisample: u32, pub shaderStorageImageReadWithoutFormat: u32, pub shaderStorageImageWriteWithoutFormat: u32, pub shaderUniformBufferArrayDynamicIndexing: u32, pub shaderSampledImageArrayDynamicIndexing: u32, pub shaderStorageBufferArrayDynamicIndexing: u32, pub shaderStorageImageArrayDynamicIndexing: u32, pub shaderClipDistance: u32, pub shaderCullDistance: u32, pub shaderFloat64: u32, pub shaderInt64: u32, pub shaderInt16: u32, pub shaderResourceResidency: u32, pub shaderResourceMinLod: u32, pub sparseBinding: u32, pub sparseResidencyBuffer: u32, pub sparseResidencyImage2D: u32, pub sparseResidencyImage3D: u32, pub sparseResidency2Samples: u32, pub sparseResidency4Samples: u32, pub sparseResidency8Samples: u32, pub sparseResidency16Samples: u32, pub sparseResidencyAliased: u32, pub variableMultisampleRate: u32, pub inheritedQueries: u32 }
impl Default for VkPhysicalDeviceFeatures { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceFeatures2 { pub sType: VkStructureType, pub pNext: *mut c_void, pub features: VkPhysicalDeviceFeatures }
impl Default for VkPhysicalDeviceFeatures2 { fn default() -> Self { VkPhysicalDeviceFeatures2 { sType: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceLimits { pub maxImageDimension1D: u32, pub maxImageDimension2D: u32, pub maxImageDimension3D: u32, pub maxImageDimensionCube: u32, pub maxImageArrayLayers: u32, pub maxTexelBufferElements: u32, pub maxUniformBufferRange: u32, pub maxStorageBufferRange: u32, pub maxPushConstantsSize: u32, pub maxMemoryAllocationCount: u32, pub maxSamplerAllocationCount: u32, pub bufferImageGranularity: u64, pub sparseAddressSpaceSize: u64, pub maxBoundDescriptorSets: u32, pub maxPerStageDescriptorSamplers: u32, pub maxPerStageDescriptorUniformBuffers: u32, pub maxPerStageDescriptorStorageBuffers: u32, pub maxPerStageDescriptorSampledImages: u32, pub maxPerStageDescriptorStorageImages: u32, pub maxPerStageDescriptorInputAttachments: u32, pub maxPerStageResources: u32, pub maxDescriptorSetSamplers: u32, pub maxDescriptorSetUniformBuffers: u32, pub maxDescriptorSetUniformBuffersDynamic: u32, pub maxDescriptorSetStorageBuffers: u32, pub maxDescriptorSetStorageBuffersDynamic: u32, pub maxDescriptorSetSampledImages: u32, pub maxDescriptorSetStorageImages: u32, pub maxDescriptorSetInputAttachments: u32, pub maxVertexInputAttributes: u32, pub maxVertexInputBindings: u32, pub maxVertexInputAttributeOffset: u32, pub maxVertexInputBindingStride: u32, pub maxVertexOutputComponents: u32, pub maxTessellationGenerationLevel: u32, pub maxTessellationPatchSize: u32, pub maxTessellationControlPerVertexInputComponents: u32, pub maxTessellationControlPerVertexOutputComponents: u32, pub maxTessellationControlPerPatchOutputComponents: u32, pub maxTessellationControlTotalOutputComponents: u32, pub maxTessellationEvaluationInputComponents: u32, pub maxTessellationEvaluationOutputComponents: u32, pub maxGeometryShaderInvocations: u32, pub maxGeometryInputComponents: u32, pub maxGeometryOutputComponents: u32, pub maxGeometryOutputVertices: u32, pub maxGeometryTotalOutputComponents: u32, pub maxFragmentInputComponents: u32, pub maxFragmentOutputAttachments: u32, pub maxFragmentDualSrcAttachments: u32, pub maxFragmentCombinedOutputResources: u32, pub maxComputeSharedMemorySize: u32, pub maxComputeWorkGroupCount: [u32; 3], pub maxComputeWorkGroupInvocations: u32, pub maxComputeWorkGroupSize: [u32; 3], pub subPixelPrecisionBits: u32, pub subTexelPrecisionBits: u32, pub mipmapPrecisionBits: u32, pub maxDrawIndexedIndexValue: u32, pub maxDrawIndirectCount: u32, pub maxSamplerLodBias: f32, pub maxSamplerAnisotropy: f32, pub maxViewports: u32, pub maxViewportDimensions: [u32; 2], pub viewportBoundsRange: [f32; 2], pub viewportSubPixelBits: u32, pub minMemoryMapAlignment: usize, pub minTexelBufferOffsetAlignment: u64, pub minUniformBufferOffsetAlignment: u64, pub minStorageBufferOffsetAlignment: u64, pub minTexelOffset: i32, pub maxTexelOffset: u32, pub minTexelGatherOffset: i32, pub maxTexelGatherOffset: u32, pub minInterpolationOffset: f32, pub maxInterpolationOffset: f32, pub subPixelInterpolationOffsetBits: u32, pub maxFramebufferWidth: u32, pub maxFramebufferHeight: u32, pub maxFramebufferLayers: u32, pub framebufferColorSampleCounts: VkSampleCountFlags, pub framebufferDepthSampleCounts: VkSampleCountFlags, pub framebufferStencilSampleCounts: VkSampleCountFlags, pub framebufferNoAttachmentsSampleCounts: VkSampleCountFlags, pub maxColorAttachments: u32, pub sampledImageColorSampleCounts: VkSampleCountFlags, pub sampledImageIntegerSampleCounts: VkSampleCountFlags, pub sampledImageDepthSampleCounts: VkSampleCountFlags, pub sampledImageStencilSampleCounts: VkSampleCountFlags, pub storageImageSampleCounts: VkSampleCountFlags, pub maxSampleMaskWords: u32, pub timestampComputeAndGraphics: u32, pub timestampPeriod: f32, pub maxClipDistances: u32, pub maxCullDistances: u32, pub maxCombinedClipAndCullDistances: u32, pub discreteQueuePriorities: u32, pub pointSizeRange: [f32; 2], pub lineWidthRange: [f32; 2], pub pointSizeGranularity: f32, pub lineWidthGranularity: f32, pub strictLines: u32, pub standardSampleLocations: u32, pub optimalBufferCopyOffsetAlignment: u64, pub optimalBufferCopyRowPitchAlignment: u64, pub nonCoherentAtomSize: u64 }
impl Default for VkPhysicalDeviceLimits { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceMemoryProperties { pub memoryTypeCount: u32, pub memoryTypes: [VkMemoryType; 32], pub memoryHeapCount: u32, pub memoryHeaps: [VkMemoryHeap; 16] }
impl Default for VkPhysicalDeviceMemoryProperties { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceProperties { pub apiVersion: u32, pub driverVersion: u32, pub vendorID: u32, pub deviceID: u32, pub deviceType: VkPhysicalDeviceType, pub deviceName: [c_char; 256], pub pipelineCacheUUID: [u8; 16], pub limits: VkPhysicalDeviceLimits, pub sparseProperties: VkPhysicalDeviceSparseProperties }
impl Default for VkPhysicalDeviceProperties { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceProperties2 { pub sType: VkStructureType, pub pNext: *mut c_void, pub properties: VkPhysicalDeviceProperties }
impl Default for VkPhysicalDeviceProperties2 { fn default() -> Self { VkPhysicalDeviceProperties2 { sType: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceRayQueryFeaturesKHR { pub sType: VkStructureType, pub pNext: *mut c_void, pub rayQuery: u32 }
impl Default for VkPhysicalDeviceRayQueryFeaturesKHR { fn default() -> Self { VkPhysicalDeviceRayQueryFeaturesKHR { sType: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_QUERY_FEATURES_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceShaderDemoteToHelperInvocationFeatures { pub sType: VkStructureType, pub pNext: *mut c_void, pub shaderDemoteToHelperInvocation: u32 }
impl Default for VkPhysicalDeviceShaderDemoteToHelperInvocationFeatures { fn default() -> Self { VkPhysicalDeviceShaderDemoteToHelperInvocationFeatures { sType: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_DEMOTE_TO_HELPER_INVOCATION_FEATURES, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceSparseProperties { pub residencyStandard2DBlockShape: u32, pub residencyStandard2DMultisampleBlockShape: u32, pub residencyStandard3DBlockShape: u32, pub residencyAlignedMipSize: u32, pub residencyNonResidentStrict: u32 }
impl Default for VkPhysicalDeviceSparseProperties { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceSynchronization2Features { pub sType: VkStructureType, pub pNext: *mut c_void, pub synchronization2: u32 }
impl Default for VkPhysicalDeviceSynchronization2Features { fn default() -> Self { VkPhysicalDeviceSynchronization2Features { sType: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SYNCHRONIZATION_2_FEATURES, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceVulkan11Features { pub sType: VkStructureType, pub pNext: *mut c_void, pub storageBuffer16BitAccess: u32, pub uniformAndStorageBuffer16BitAccess: u32, pub storagePushConstant16: u32, pub storageInputOutput16: u32, pub multiview: u32, pub multiviewGeometryShader: u32, pub multiviewTessellationShader: u32, pub variablePointersStorageBuffer: u32, pub variablePointers: u32, pub protectedMemory: u32, pub samplerYcbcrConversion: u32, pub shaderDrawParameters: u32 }
impl Default for VkPhysicalDeviceVulkan11Features { fn default() -> Self { VkPhysicalDeviceVulkan11Features { sType: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceVulkan11Properties { pub sType: VkStructureType, pub pNext: *mut c_void, pub deviceUUID: [u8; 16], pub driverUUID: [u8; 16], pub deviceLUID: [u8; 8], pub deviceNodeMask: u32, pub deviceLUIDValid: u32, pub subgroupSize: u32, pub subgroupSupportedStages: VkShaderStageFlags, pub subgroupSupportedOperations: VkSubgroupFeatureFlags, pub subgroupQuadOperationsInAllStages: u32, pub pointClippingBehavior: VkPointClippingBehavior, pub maxMultiviewViewCount: u32, pub maxMultiviewInstanceIndex: u32, pub protectedNoFault: u32, pub maxPerSetDescriptors: u32, pub maxMemoryAllocationSize: u64 }
impl Default for VkPhysicalDeviceVulkan11Properties { fn default() -> Self { VkPhysicalDeviceVulkan11Properties { sType: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_PROPERTIES, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceVulkan12Features { pub sType: VkStructureType, pub pNext: *mut c_void, pub samplerMirrorClampToEdge: u32, pub drawIndirectCount: u32, pub storageBuffer8BitAccess: u32, pub uniformAndStorageBuffer8BitAccess: u32, pub storagePushConstant8: u32, pub shaderBufferInt64Atomics: u32, pub shaderSharedInt64Atomics: u32, pub shaderFloat16: u32, pub shaderInt8: u32, pub descriptorIndexing: u32, pub shaderInputAttachmentArrayDynamicIndexing: u32, pub shaderUniformTexelBufferArrayDynamicIndexing: u32, pub shaderStorageTexelBufferArrayDynamicIndexing: u32, pub shaderUniformBufferArrayNonUniformIndexing: u32, pub shaderSampledImageArrayNonUniformIndexing: u32, pub shaderStorageBufferArrayNonUniformIndexing: u32, pub shaderStorageImageArrayNonUniformIndexing: u32, pub shaderInputAttachmentArrayNonUniformIndexing: u32, pub shaderUniformTexelBufferArrayNonUniformIndexing: u32, pub shaderStorageTexelBufferArrayNonUniformIndexing: u32, pub descriptorBindingUniformBufferUpdateAfterBind: u32, pub descriptorBindingSampledImageUpdateAfterBind: u32, pub descriptorBindingStorageImageUpdateAfterBind: u32, pub descriptorBindingStorageBufferUpdateAfterBind: u32, pub descriptorBindingUniformTexelBufferUpdateAfterBind: u32, pub descriptorBindingStorageTexelBufferUpdateAfterBind: u32, pub descriptorBindingUpdateUnusedWhilePending: u32, pub descriptorBindingPartiallyBound: u32, pub descriptorBindingVariableDescriptorCount: u32, pub runtimeDescriptorArray: u32, pub samplerFilterMinmax: u32, pub scalarBlockLayout: u32, pub imagelessFramebuffer: u32, pub uniformBufferStandardLayout: u32, pub shaderSubgroupExtendedTypes: u32, pub separateDepthStencilLayouts: u32, pub hostQueryReset: u32, pub timelineSemaphore: u32, pub bufferDeviceAddress: u32, pub bufferDeviceAddressCaptureReplay: u32, pub bufferDeviceAddressMultiDevice: u32, pub vulkanMemoryModel: u32, pub vulkanMemoryModelDeviceScope: u32, pub vulkanMemoryModelAvailabilityVisibilityChains: u32, pub shaderOutputViewportIndex: u32, pub shaderOutputLayer: u32, pub subgroupBroadcastDynamicId: u32 }
impl Default for VkPhysicalDeviceVulkan12Features { fn default() -> Self { VkPhysicalDeviceVulkan12Features { sType: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceVulkan12Properties { pub sType: VkStructureType, pub pNext: *mut c_void, pub driverID: VkDriverId, pub driverName: [c_char; 256], pub driverInfo: [c_char; 256], pub conformanceVersion: VkConformanceVersion, pub denormBehaviorIndependence: VkShaderFloatControlsIndependence, pub roundingModeIndependence: VkShaderFloatControlsIndependence, pub shaderSignedZeroInfNanPreserveFloat16: u32, pub shaderSignedZeroInfNanPreserveFloat32: u32, pub shaderSignedZeroInfNanPreserveFloat64: u32, pub shaderDenormPreserveFloat16: u32, pub shaderDenormPreserveFloat32: u32, pub shaderDenormPreserveFloat64: u32, pub shaderDenormFlushToZeroFloat16: u32, pub shaderDenormFlushToZeroFloat32: u32, pub shaderDenormFlushToZeroFloat64: u32, pub shaderRoundingModeRTEFloat16: u32, pub shaderRoundingModeRTEFloat32: u32, pub shaderRoundingModeRTEFloat64: u32, pub shaderRoundingModeRTZFloat16: u32, pub shaderRoundingModeRTZFloat32: u32, pub shaderRoundingModeRTZFloat64: u32, pub maxUpdateAfterBindDescriptorsInAllPools: u32, pub shaderUniformBufferArrayNonUniformIndexingNative: u32, pub shaderSampledImageArrayNonUniformIndexingNative: u32, pub shaderStorageBufferArrayNonUniformIndexingNative: u32, pub shaderStorageImageArrayNonUniformIndexingNative: u32, pub shaderInputAttachmentArrayNonUniformIndexingNative: u32, pub robustBufferAccessUpdateAfterBind: u32, pub quadDivergentImplicitLod: u32, pub maxPerStageDescriptorUpdateAfterBindSamplers: u32, pub maxPerStageDescriptorUpdateAfterBindUniformBuffers: u32, pub maxPerStageDescriptorUpdateAfterBindStorageBuffers: u32, pub maxPerStageDescriptorUpdateAfterBindSampledImages: u32, pub maxPerStageDescriptorUpdateAfterBindStorageImages: u32, pub maxPerStageDescriptorUpdateAfterBindInputAttachments: u32, pub maxPerStageUpdateAfterBindResources: u32, pub maxDescriptorSetUpdateAfterBindSamplers: u32, pub maxDescriptorSetUpdateAfterBindUniformBuffers: u32, pub maxDescriptorSetUpdateAfterBindUniformBuffersDynamic: u32, pub maxDescriptorSetUpdateAfterBindStorageBuffers: u32, pub maxDescriptorSetUpdateAfterBindStorageBuffersDynamic: u32, pub maxDescriptorSetUpdateAfterBindSampledImages: u32, pub maxDescriptorSetUpdateAfterBindStorageImages: u32, pub maxDescriptorSetUpdateAfterBindInputAttachments: u32, pub supportedDepthResolveModes: VkResolveModeFlags, pub supportedStencilResolveModes: VkResolveModeFlags, pub independentResolveNone: u32, pub independentResolve: u32, pub filterMinmaxSingleComponentFormats: u32, pub filterMinmaxImageComponentMapping: u32, pub maxTimelineSemaphoreValueDifference: u64, pub framebufferIntegerColorSampleCounts: VkSampleCountFlags }
impl Default for VkPhysicalDeviceVulkan12Properties { fn default() -> Self { VkPhysicalDeviceVulkan12Properties { sType: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_PROPERTIES, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPhysicalDeviceVulkan13Features { pub sType: VkStructureType, pub pNext: *mut c_void, pub robustImageAccess: u32, pub inlineUniformBlock: u32, pub descriptorBindingInlineUniformBlockUpdateAfterBind: u32, pub pipelineCreationCacheControl: u32, pub privateData: u32, pub shaderDemoteToHelperInvocation: u32, pub shaderTerminateInvocation: u32, pub subgroupSizeControl: u32, pub computeFullSubgroups: u32, pub synchronization2: u32, pub textureCompressionASTC_HDR: u32, pub shaderZeroInitializeWorkgroupMemory: u32, pub dynamicRendering: u32, pub shaderIntegerDotProduct: u32, pub maintenance4: u32 }
impl Default for VkPhysicalDeviceVulkan13Features { fn default() -> Self { VkPhysicalDeviceVulkan13Features { sType: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPipelineCacheCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkPipelineCacheCreateFlags, pub initialDataSize: usize, pub pInitialData: *const c_void }
impl Default for VkPipelineCacheCreateInfo { fn default() -> Self { VkPipelineCacheCreateInfo { sType: VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPipelineColorBlendAttachmentState { pub blendEnable: u32, pub srcColorBlendFactor: VkBlendFactor, pub dstColorBlendFactor: VkBlendFactor, pub colorBlendOp: VkBlendOp, pub srcAlphaBlendFactor: VkBlendFactor, pub dstAlphaBlendFactor: VkBlendFactor, pub alphaBlendOp: VkBlendOp, pub colorWriteMask: VkColorComponentFlags }
impl Default for VkPipelineColorBlendAttachmentState { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPipelineColorBlendStateCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkPipelineColorBlendStateCreateFlags, pub logicOpEnable: u32, pub logicOp: VkLogicOp, pub attachmentCount: u32, pub pAttachments: *const VkPipelineColorBlendAttachmentState, pub blendConstants: [f32; 4] }
impl Default for VkPipelineColorBlendStateCreateInfo { fn default() -> Self { VkPipelineColorBlendStateCreateInfo { sType: VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPipelineDepthStencilStateCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkPipelineDepthStencilStateCreateFlags, pub depthTestEnable: u32, pub depthWriteEnable: u32, pub depthCompareOp: VkCompareOp, pub depthBoundsTestEnable: u32, pub stencilTestEnable: u32, pub front: VkStencilOpState, pub back: VkStencilOpState, pub minDepthBounds: f32, pub maxDepthBounds: f32 }
impl Default for VkPipelineDepthStencilStateCreateInfo { fn default() -> Self { VkPipelineDepthStencilStateCreateInfo { sType: VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPipelineDynamicStateCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkPipelineDynamicStateCreateFlags, pub dynamicStateCount: u32, pub pDynamicStates: *const VkDynamicState }
impl Default for VkPipelineDynamicStateCreateInfo { fn default() -> Self { VkPipelineDynamicStateCreateInfo { sType: VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPipelineInputAssemblyStateCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkPipelineInputAssemblyStateCreateFlags, pub topology: VkPrimitiveTopology, pub primitiveRestartEnable: u32 }
impl Default for VkPipelineInputAssemblyStateCreateInfo { fn default() -> Self { VkPipelineInputAssemblyStateCreateInfo { sType: VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPipelineLayoutCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkPipelineLayoutCreateFlags, pub setLayoutCount: u32, pub pSetLayouts: *const VkDescriptorSetLayout, pub pushConstantRangeCount: u32, pub pPushConstantRanges: *const VkPushConstantRange }
impl Default for VkPipelineLayoutCreateInfo { fn default() -> Self { VkPipelineLayoutCreateInfo { sType: VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPipelineMultisampleStateCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkPipelineMultisampleStateCreateFlags, pub rasterizationSamples: VkSampleCountFlagBits, pub sampleShadingEnable: u32, pub minSampleShading: f32, pub pSampleMask: *const u32, pub alphaToCoverageEnable: u32, pub alphaToOneEnable: u32 }
impl Default for VkPipelineMultisampleStateCreateInfo { fn default() -> Self { VkPipelineMultisampleStateCreateInfo { sType: VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPipelineRasterizationStateCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkPipelineRasterizationStateCreateFlags, pub depthClampEnable: u32, pub rasterizerDiscardEnable: u32, pub polygonMode: VkPolygonMode, pub cullMode: VkCullModeFlags, pub frontFace: VkFrontFace, pub depthBiasEnable: u32, pub depthBiasConstantFactor: f32, pub depthBiasClamp: f32, pub depthBiasSlopeFactor: f32, pub lineWidth: f32 }
impl Default for VkPipelineRasterizationStateCreateInfo { fn default() -> Self { VkPipelineRasterizationStateCreateInfo { sType: VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPipelineRenderingCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub viewMask: u32, pub colorAttachmentCount: u32, pub pColorAttachmentFormats: *const VkFormat, pub depthAttachmentFormat: VkFormat, pub stencilAttachmentFormat: VkFormat }
impl Default for VkPipelineRenderingCreateInfo { fn default() -> Self { VkPipelineRenderingCreateInfo { sType: VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPipelineShaderStageCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkPipelineShaderStageCreateFlags, pub stage: VkShaderStageFlagBits, pub module: VkShaderModule, pub pName: *const c_char, pub pSpecializationInfo: *const VkSpecializationInfo }
impl Default for VkPipelineShaderStageCreateInfo { fn default() -> Self { VkPipelineShaderStageCreateInfo { sType: VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPipelineTessellationStateCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkPipelineTessellationStateCreateFlags, pub patchControlPoints: u32 }
impl Default for VkPipelineTessellationStateCreateInfo { fn default() -> Self { VkPipelineTessellationStateCreateInfo { sType: VK_STRUCTURE_TYPE_PIPELINE_TESSELLATION_STATE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPipelineVertexInputStateCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkPipelineVertexInputStateCreateFlags, pub vertexBindingDescriptionCount: u32, pub pVertexBindingDescriptions: *const VkVertexInputBindingDescription, pub vertexAttributeDescriptionCount: u32, pub pVertexAttributeDescriptions: *const VkVertexInputAttributeDescription }
impl Default for VkPipelineVertexInputStateCreateInfo { fn default() -> Self { VkPipelineVertexInputStateCreateInfo { sType: VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPipelineViewportStateCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkPipelineViewportStateCreateFlags, pub viewportCount: u32, pub pViewports: *const VkViewport, pub scissorCount: u32, pub pScissors: *const VkRect2D }
impl Default for VkPipelineViewportStateCreateInfo { fn default() -> Self { VkPipelineViewportStateCreateInfo { sType: VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPresentInfoKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub waitSemaphoreCount: u32, pub pWaitSemaphores: *const VkSemaphore, pub swapchainCount: u32, pub pSwapchains: *const VkSwapchainKHR, pub pImageIndices: *const u32, pub pResults: *mut VkResult }
impl Default for VkPresentInfoKHR { fn default() -> Self { VkPresentInfoKHR { sType: VK_STRUCTURE_TYPE_PRESENT_INFO_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkPushConstantRange { pub stageFlags: VkShaderStageFlags, pub offset: u32, pub size: u32 }
impl Default for VkPushConstantRange { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkQueryPoolCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkQueryPoolCreateFlags, pub queryType: VkQueryType, pub queryCount: u32, pub pipelineStatistics: VkQueryPipelineStatisticFlags }
impl Default for VkQueryPoolCreateInfo { fn default() -> Self { VkQueryPoolCreateInfo { sType: VK_STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkQueueFamilyProperties { pub queueFlags: VkQueueFlags, pub queueCount: u32, pub timestampValidBits: u32, pub minImageTransferGranularity: VkExtent3D }
impl Default for VkQueueFamilyProperties { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkRect2D { pub offset: VkOffset2D, pub extent: VkExtent2D }
impl Default for VkRect2D { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkRenderingAttachmentInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub imageView: VkImageView, pub imageLayout: VkImageLayout, pub resolveMode: VkResolveModeFlagBits, pub resolveImageView: VkImageView, pub resolveImageLayout: VkImageLayout, pub loadOp: VkAttachmentLoadOp, pub storeOp: VkAttachmentStoreOp, pub clearValue: VkClearValue }
impl Default for VkRenderingAttachmentInfo { fn default() -> Self { VkRenderingAttachmentInfo { sType: VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkRenderingInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkRenderingFlags, pub renderArea: VkRect2D, pub layerCount: u32, pub viewMask: u32, pub colorAttachmentCount: u32, pub pColorAttachments: *const VkRenderingAttachmentInfo, pub pDepthAttachment: *const VkRenderingAttachmentInfo, pub pStencilAttachment: *const VkRenderingAttachmentInfo }
impl Default for VkRenderingInfo { fn default() -> Self { VkRenderingInfo { sType: VK_STRUCTURE_TYPE_RENDERING_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkSamplerCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkSamplerCreateFlags, pub magFilter: VkFilter, pub minFilter: VkFilter, pub mipmapMode: VkSamplerMipmapMode, pub addressModeU: VkSamplerAddressMode, pub addressModeV: VkSamplerAddressMode, pub addressModeW: VkSamplerAddressMode, pub mipLodBias: f32, pub anisotropyEnable: u32, pub maxAnisotropy: f32, pub compareEnable: u32, pub compareOp: VkCompareOp, pub minLod: f32, pub maxLod: f32, pub borderColor: VkBorderColor, pub unnormalizedCoordinates: u32 }
impl Default for VkSamplerCreateInfo { fn default() -> Self { VkSamplerCreateInfo { sType: VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkSemaphoreCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkSemaphoreCreateFlags }
impl Default for VkSemaphoreCreateInfo { fn default() -> Self { VkSemaphoreCreateInfo { sType: VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkSemaphoreSubmitInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub semaphore: VkSemaphore, pub value: u64, pub stageMask: VkPipelineStageFlags2, pub deviceIndex: u32 }
impl Default for VkSemaphoreSubmitInfo { fn default() -> Self { VkSemaphoreSubmitInfo { sType: VK_STRUCTURE_TYPE_SEMAPHORE_SUBMIT_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkSemaphoreTypeCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub semaphoreType: VkSemaphoreType, pub initialValue: u64 }
impl Default for VkSemaphoreTypeCreateInfo { fn default() -> Self { VkSemaphoreTypeCreateInfo { sType: VK_STRUCTURE_TYPE_SEMAPHORE_TYPE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkShaderModuleCreateInfo { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkShaderModuleCreateFlags, pub codeSize: usize, pub pCode: *const u32 }
impl Default for VkShaderModuleCreateInfo { fn default() -> Self { VkShaderModuleCreateInfo { sType: VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkSpecializationInfo { pub mapEntryCount: u32, pub pMapEntries: *const VkSpecializationMapEntry, pub dataSize: usize, pub pData: *const c_void }
impl Default for VkSpecializationInfo { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkSpecializationMapEntry { pub constantID: u32, pub offset: u32, pub size: usize }
impl Default for VkSpecializationMapEntry { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkStencilOpState { pub failOp: VkStencilOp, pub passOp: VkStencilOp, pub depthFailOp: VkStencilOp, pub compareOp: VkCompareOp, pub compareMask: u32, pub writeMask: u32, pub reference: u32 }
impl Default for VkStencilOpState { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkSubmitInfo2 { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkSubmitFlags, pub waitSemaphoreInfoCount: u32, pub pWaitSemaphoreInfos: *const VkSemaphoreSubmitInfo, pub commandBufferInfoCount: u32, pub pCommandBufferInfos: *const VkCommandBufferSubmitInfo, pub signalSemaphoreInfoCount: u32, pub pSignalSemaphoreInfos: *const VkSemaphoreSubmitInfo }
impl Default for VkSubmitInfo2 { fn default() -> Self { VkSubmitInfo2 { sType: VK_STRUCTURE_TYPE_SUBMIT_INFO_2, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkSurfaceCapabilitiesKHR { pub minImageCount: u32, pub maxImageCount: u32, pub currentExtent: VkExtent2D, pub minImageExtent: VkExtent2D, pub maxImageExtent: VkExtent2D, pub maxImageArrayLayers: u32, pub supportedTransforms: VkSurfaceTransformFlagsKHR, pub currentTransform: VkSurfaceTransformFlagBitsKHR, pub supportedCompositeAlpha: VkCompositeAlphaFlagsKHR, pub supportedUsageFlags: VkImageUsageFlags }
impl Default for VkSurfaceCapabilitiesKHR { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkSurfaceFormatKHR { pub format: VkFormat, pub colorSpace: VkColorSpaceKHR }
impl Default for VkSurfaceFormatKHR { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkSurfaceFullScreenExclusiveInfoEXT { pub sType: VkStructureType, pub pNext: *mut c_void, pub fullScreenExclusive: VkFullScreenExclusiveEXT }
impl Default for VkSurfaceFullScreenExclusiveInfoEXT { fn default() -> Self { VkSurfaceFullScreenExclusiveInfoEXT { sType: VK_STRUCTURE_TYPE_SURFACE_FULL_SCREEN_EXCLUSIVE_INFO_EXT, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkSwapchainCreateInfoKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkSwapchainCreateFlagsKHR, pub surface: VkSurfaceKHR, pub minImageCount: u32, pub imageFormat: VkFormat, pub imageColorSpace: VkColorSpaceKHR, pub imageExtent: VkExtent2D, pub imageArrayLayers: u32, pub imageUsage: VkImageUsageFlags, pub imageSharingMode: VkSharingMode, pub queueFamilyIndexCount: u32, pub pQueueFamilyIndices: *const u32, pub preTransform: VkSurfaceTransformFlagBitsKHR, pub compositeAlpha: VkCompositeAlphaFlagBitsKHR, pub presentMode: VkPresentModeKHR, pub clipped: u32, pub oldSwapchain: VkSwapchainKHR }
impl Default for VkSwapchainCreateInfoKHR { fn default() -> Self { VkSwapchainCreateInfoKHR { sType: VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkTransformMatrixKHR { pub matrix: [[f32; 4]; 3] }
impl Default for VkTransformMatrixKHR { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkVertexInputAttributeDescription { pub location: u32, pub binding: u32, pub format: VkFormat, pub offset: u32 }
impl Default for VkVertexInputAttributeDescription { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkVertexInputBindingDescription { pub binding: u32, pub stride: u32, pub inputRate: VkVertexInputRate }
impl Default for VkVertexInputBindingDescription { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkViewport { pub x: f32, pub y: f32, pub width: f32, pub height: f32, pub minDepth: f32, pub maxDepth: f32 }
impl Default for VkViewport { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkWaylandSurfaceCreateInfoKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkWaylandSurfaceCreateFlagsKHR, pub display: *mut c_void, pub surface: *mut c_void }
impl Default for VkWaylandSurfaceCreateInfoKHR { fn default() -> Self { VkWaylandSurfaceCreateInfoKHR { sType: VK_STRUCTURE_TYPE_WAYLAND_SURFACE_CREATE_INFO_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkWin32SurfaceCreateInfoKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkWin32SurfaceCreateFlagsKHR, pub hinstance: *mut c_void, pub hwnd: *mut c_void }
impl Default for VkWin32SurfaceCreateInfoKHR { fn default() -> Self { VkWin32SurfaceCreateInfoKHR { sType: VK_STRUCTURE_TYPE_WIN32_SURFACE_CREATE_INFO_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkWriteDescriptorSet { pub sType: VkStructureType, pub pNext: *const c_void, pub dstSet: VkDescriptorSet, pub dstBinding: u32, pub dstArrayElement: u32, pub descriptorCount: u32, pub descriptorType: VkDescriptorType, pub pImageInfo: *const VkDescriptorImageInfo, pub pBufferInfo: *const VkDescriptorBufferInfo, pub pTexelBufferView: *const VkBufferView }
impl Default for VkWriteDescriptorSet { fn default() -> Self { VkWriteDescriptorSet { sType: VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkXcbSurfaceCreateInfoKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkXcbSurfaceCreateFlagsKHR, pub connection: *mut c_void, pub window: u32 }
impl Default for VkXcbSurfaceCreateInfoKHR { fn default() -> Self { VkXcbSurfaceCreateInfoKHR { sType: VK_STRUCTURE_TYPE_XCB_SURFACE_CREATE_INFO_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub struct VkXlibSurfaceCreateInfoKHR { pub sType: VkStructureType, pub pNext: *const c_void, pub flags: VkXlibSurfaceCreateFlagsKHR, pub dpy: *mut c_void, pub window: std::ffi::c_ulong }
impl Default for VkXlibSurfaceCreateInfoKHR { fn default() -> Self { VkXlibSurfaceCreateInfoKHR { sType: VK_STRUCTURE_TYPE_XLIB_SURFACE_CREATE_INFO_KHR, ..unsafe { std::mem::zeroed() } } } }
#[repr(C)] #[derive(Clone, Copy)] pub union VkAccelerationStructureGeometryDataKHR { pub triangles: VkAccelerationStructureGeometryTrianglesDataKHR, pub aabbs: VkAccelerationStructureGeometryAabbsDataKHR, pub instances: VkAccelerationStructureGeometryInstancesDataKHR }
impl Default for VkAccelerationStructureGeometryDataKHR { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub union VkClearColorValue { pub float32: [f32; 4], pub int32: [i32; 4], pub uint32: [u32; 4] }
impl Default for VkClearColorValue { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub union VkClearValue { pub color: VkClearColorValue, pub depthStencil: VkClearDepthStencilValue }
impl Default for VkClearValue { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub union VkDeviceOrHostAddressConstKHR { pub deviceAddress: u64, pub hostAddress: *const c_void }
impl Default for VkDeviceOrHostAddressConstKHR { fn default() -> Self { unsafe { std::mem::zeroed() } } }
#[repr(C)] #[derive(Clone, Copy)] pub union VkDeviceOrHostAddressKHR { pub deviceAddress: u64, pub hostAddress: *mut c_void }
impl Default for VkDeviceOrHostAddressKHR { fn default() -> Self { unsafe { std::mem::zeroed() } } }

macro_rules! table { ($t:ident: $($n:ident($($a:ident: $k:ty),*) $(-> $r:ty)?;)*) => {
    pub struct $t { $($n: unsafe extern "system" fn($($k),*) $(-> $r)?),* }
    impl $t {
        /// The first name that the driver does not have is the error
        pub fn load(get: &dyn Fn(&CStr) -> *const c_void) -> Result<$t, String> {
            // SAFETY: the pointers come from the Vulkan loader under these names, the signatures from the official headers
            Ok($t { $($n: { let f = get(unsafe { CStr::from_bytes_with_nul_unchecked(concat!(stringify!($n), "\0").as_bytes()) }); if f.is_null() { return Err(concat!("The graphics driver has no ", stringify!($n)).into()); } unsafe { std::mem::transmute::<*const c_void, unsafe extern "system" fn($($k),*) $(-> $r)?>(f) } }),* })
        }
        $(pub fn $n(&self, $($a: $k),*) $(-> $r)? { unsafe { (self.$n)($($a),*) } })*
    }
} }
table! { Instance:
    vkCreateAndroidSurfaceKHR(instance: VkInstance, pCreateInfo: *const VkAndroidSurfaceCreateInfoKHR, pAllocator: *const VkAllocationCallbacks, pSurface: *mut VkSurfaceKHR) -> VkResult;
    vkCreateDebugUtilsMessengerEXT(instance: VkInstance, pCreateInfo: *const VkDebugUtilsMessengerCreateInfoEXT, pAllocator: *const VkAllocationCallbacks, pMessenger: *mut VkDebugUtilsMessengerEXT) -> VkResult;
    vkCreateDevice(physicalDevice: VkPhysicalDevice, pCreateInfo: *const VkDeviceCreateInfo, pAllocator: *const VkAllocationCallbacks, pDevice: *mut VkDevice) -> VkResult;
    vkCreateMetalSurfaceEXT(instance: VkInstance, pCreateInfo: *const VkMetalSurfaceCreateInfoEXT, pAllocator: *const VkAllocationCallbacks, pSurface: *mut VkSurfaceKHR) -> VkResult;
    vkCreateWaylandSurfaceKHR(instance: VkInstance, pCreateInfo: *const VkWaylandSurfaceCreateInfoKHR, pAllocator: *const VkAllocationCallbacks, pSurface: *mut VkSurfaceKHR) -> VkResult;
    vkCreateWin32SurfaceKHR(instance: VkInstance, pCreateInfo: *const VkWin32SurfaceCreateInfoKHR, pAllocator: *const VkAllocationCallbacks, pSurface: *mut VkSurfaceKHR) -> VkResult;
    vkCreateXcbSurfaceKHR(instance: VkInstance, pCreateInfo: *const VkXcbSurfaceCreateInfoKHR, pAllocator: *const VkAllocationCallbacks, pSurface: *mut VkSurfaceKHR) -> VkResult;
    vkCreateXlibSurfaceKHR(instance: VkInstance, pCreateInfo: *const VkXlibSurfaceCreateInfoKHR, pAllocator: *const VkAllocationCallbacks, pSurface: *mut VkSurfaceKHR) -> VkResult;
    vkDestroySurfaceKHR(instance: VkInstance, surface: VkSurfaceKHR, pAllocator: *const VkAllocationCallbacks);
    vkEnumerateDeviceExtensionProperties(physicalDevice: VkPhysicalDevice, pLayerName: *const c_char, pPropertyCount: *mut u32, pProperties: *mut VkExtensionProperties) -> VkResult;
    vkEnumeratePhysicalDevices(instance: VkInstance, pPhysicalDeviceCount: *mut u32, pPhysicalDevices: *mut VkPhysicalDevice) -> VkResult;
    vkGetPhysicalDeviceFeatures2(physicalDevice: VkPhysicalDevice, pFeatures: *mut VkPhysicalDeviceFeatures2);
    vkGetPhysicalDeviceFormatProperties(physicalDevice: VkPhysicalDevice, format: VkFormat, pFormatProperties: *mut VkFormatProperties);
    vkGetPhysicalDeviceMemoryProperties(physicalDevice: VkPhysicalDevice, pMemoryProperties: *mut VkPhysicalDeviceMemoryProperties);
    vkGetPhysicalDeviceProperties2(physicalDevice: VkPhysicalDevice, pProperties: *mut VkPhysicalDeviceProperties2);
    vkGetPhysicalDeviceQueueFamilyProperties(physicalDevice: VkPhysicalDevice, pQueueFamilyPropertyCount: *mut u32, pQueueFamilyProperties: *mut VkQueueFamilyProperties);
    vkGetPhysicalDeviceSurfaceCapabilitiesKHR(physicalDevice: VkPhysicalDevice, surface: VkSurfaceKHR, pSurfaceCapabilities: *mut VkSurfaceCapabilitiesKHR) -> VkResult;
    vkGetPhysicalDeviceSurfaceFormatsKHR(physicalDevice: VkPhysicalDevice, surface: VkSurfaceKHR, pSurfaceFormatCount: *mut u32, pSurfaceFormats: *mut VkSurfaceFormatKHR) -> VkResult;
    vkGetPhysicalDeviceSurfacePresentModesKHR(physicalDevice: VkPhysicalDevice, surface: VkSurfaceKHR, pPresentModeCount: *mut u32, pPresentModes: *mut VkPresentModeKHR) -> VkResult;
    vkGetPhysicalDeviceSurfaceSupportKHR(physicalDevice: VkPhysicalDevice, queueFamilyIndex: u32, surface: VkSurfaceKHR, pSupported: *mut u32) -> VkResult;
}
table! { Device:
    vkAcquireNextImageKHR(device: VkDevice, swapchain: VkSwapchainKHR, timeout: u64, semaphore: VkSemaphore, fence: VkFence, pImageIndex: *mut u32) -> VkResult;
    vkAllocateCommandBuffers(device: VkDevice, pAllocateInfo: *const VkCommandBufferAllocateInfo, pCommandBuffers: *mut VkCommandBuffer) -> VkResult;
    vkAllocateDescriptorSets(device: VkDevice, pAllocateInfo: *const VkDescriptorSetAllocateInfo, pDescriptorSets: *mut VkDescriptorSet) -> VkResult;
    vkAllocateMemory(device: VkDevice, pAllocateInfo: *const VkMemoryAllocateInfo, pAllocator: *const VkAllocationCallbacks, pMemory: *mut VkDeviceMemory) -> VkResult;
    vkAntiLagUpdateAMD(device: VkDevice, pData: *const VkAntiLagDataAMD);
    vkBeginCommandBuffer(commandBuffer: VkCommandBuffer, pBeginInfo: *const VkCommandBufferBeginInfo) -> VkResult;
    vkBindBufferMemory(device: VkDevice, buffer: VkBuffer, memory: VkDeviceMemory, memoryOffset: u64) -> VkResult;
    vkBindImageMemory(device: VkDevice, image: VkImage, memory: VkDeviceMemory, memoryOffset: u64) -> VkResult;
    vkCmdBeginRendering(commandBuffer: VkCommandBuffer, pRenderingInfo: *const VkRenderingInfo);
    vkCmdBindDescriptorSets(commandBuffer: VkCommandBuffer, pipelineBindPoint: VkPipelineBindPoint, layout: VkPipelineLayout, firstSet: u32, descriptorSetCount: u32, pDescriptorSets: *const VkDescriptorSet, dynamicOffsetCount: u32, pDynamicOffsets: *const u32);
    vkCmdBindIndexBuffer(commandBuffer: VkCommandBuffer, buffer: VkBuffer, offset: u64, indexType: VkIndexType);
    vkCmdBindPipeline(commandBuffer: VkCommandBuffer, pipelineBindPoint: VkPipelineBindPoint, pipeline: VkPipeline);
    vkCmdBlitImage(commandBuffer: VkCommandBuffer, srcImage: VkImage, srcImageLayout: VkImageLayout, dstImage: VkImage, dstImageLayout: VkImageLayout, regionCount: u32, pRegions: *const VkImageBlit, filter: VkFilter);
    vkCmdBuildAccelerationStructuresKHR(commandBuffer: VkCommandBuffer, infoCount: u32, pInfos: *const VkAccelerationStructureBuildGeometryInfoKHR, ppBuildRangeInfos: *const *const VkAccelerationStructureBuildRangeInfoKHR);
    vkCmdClearColorImage(commandBuffer: VkCommandBuffer, image: VkImage, imageLayout: VkImageLayout, pColor: *const VkClearColorValue, rangeCount: u32, pRanges: *const VkImageSubresourceRange);
    vkCmdCopyAccelerationStructureKHR(commandBuffer: VkCommandBuffer, pInfo: *const VkCopyAccelerationStructureInfoKHR);
    vkCmdCopyBuffer(commandBuffer: VkCommandBuffer, srcBuffer: VkBuffer, dstBuffer: VkBuffer, regionCount: u32, pRegions: *const VkBufferCopy);
    vkCmdCopyBufferToImage(commandBuffer: VkCommandBuffer, srcBuffer: VkBuffer, dstImage: VkImage, dstImageLayout: VkImageLayout, regionCount: u32, pRegions: *const VkBufferImageCopy);
    vkCmdCopyImage(commandBuffer: VkCommandBuffer, srcImage: VkImage, srcImageLayout: VkImageLayout, dstImage: VkImage, dstImageLayout: VkImageLayout, regionCount: u32, pRegions: *const VkImageCopy);
    vkCmdCopyImageToBuffer(commandBuffer: VkCommandBuffer, srcImage: VkImage, srcImageLayout: VkImageLayout, dstBuffer: VkBuffer, regionCount: u32, pRegions: *const VkBufferImageCopy);
    vkCmdDispatch(commandBuffer: VkCommandBuffer, groupCountX: u32, groupCountY: u32, groupCountZ: u32);
    vkCmdDraw(commandBuffer: VkCommandBuffer, vertexCount: u32, instanceCount: u32, firstVertex: u32, firstInstance: u32);
    vkCmdDrawIndexed(commandBuffer: VkCommandBuffer, indexCount: u32, instanceCount: u32, firstIndex: u32, vertexOffset: i32, firstInstance: u32);
    vkCmdDrawIndexedIndirect(commandBuffer: VkCommandBuffer, buffer: VkBuffer, offset: u64, drawCount: u32, stride: u32);
    vkCmdDrawIndexedIndirectCount(commandBuffer: VkCommandBuffer, buffer: VkBuffer, offset: u64, countBuffer: VkBuffer, countBufferOffset: u64, maxDrawCount: u32, stride: u32);
    vkCmdEndRendering(commandBuffer: VkCommandBuffer);
    vkCmdPipelineBarrier2(commandBuffer: VkCommandBuffer, pDependencyInfo: *const VkDependencyInfo);
    vkCmdPushConstants(commandBuffer: VkCommandBuffer, layout: VkPipelineLayout, stageFlags: VkShaderStageFlags, offset: u32, size: u32, pValues: *const c_void);
    vkCmdResetQueryPool(commandBuffer: VkCommandBuffer, queryPool: VkQueryPool, firstQuery: u32, queryCount: u32);
    vkCmdSetScissor(commandBuffer: VkCommandBuffer, firstScissor: u32, scissorCount: u32, pScissors: *const VkRect2D);
    vkCmdSetViewport(commandBuffer: VkCommandBuffer, firstViewport: u32, viewportCount: u32, pViewports: *const VkViewport);
    vkCmdWriteAccelerationStructuresPropertiesKHR(commandBuffer: VkCommandBuffer, accelerationStructureCount: u32, pAccelerationStructures: *const VkAccelerationStructureKHR, queryType: VkQueryType, queryPool: VkQueryPool, firstQuery: u32);
    vkCmdWriteTimestamp2(commandBuffer: VkCommandBuffer, stage: VkPipelineStageFlags2, queryPool: VkQueryPool, query: u32);
    vkCreateAccelerationStructureKHR(device: VkDevice, pCreateInfo: *const VkAccelerationStructureCreateInfoKHR, pAllocator: *const VkAllocationCallbacks, pAccelerationStructure: *mut VkAccelerationStructureKHR) -> VkResult;
    vkCreateBuffer(device: VkDevice, pCreateInfo: *const VkBufferCreateInfo, pAllocator: *const VkAllocationCallbacks, pBuffer: *mut VkBuffer) -> VkResult;
    vkCreateCommandPool(device: VkDevice, pCreateInfo: *const VkCommandPoolCreateInfo, pAllocator: *const VkAllocationCallbacks, pCommandPool: *mut VkCommandPool) -> VkResult;
    vkCreateComputePipelines(device: VkDevice, pipelineCache: VkPipelineCache, createInfoCount: u32, pCreateInfos: *const VkComputePipelineCreateInfo, pAllocator: *const VkAllocationCallbacks, pPipelines: *mut VkPipeline) -> VkResult;
    vkCreateDescriptorPool(device: VkDevice, pCreateInfo: *const VkDescriptorPoolCreateInfo, pAllocator: *const VkAllocationCallbacks, pDescriptorPool: *mut VkDescriptorPool) -> VkResult;
    vkCreateDescriptorSetLayout(device: VkDevice, pCreateInfo: *const VkDescriptorSetLayoutCreateInfo, pAllocator: *const VkAllocationCallbacks, pSetLayout: *mut VkDescriptorSetLayout) -> VkResult;
    vkCreateFence(device: VkDevice, pCreateInfo: *const VkFenceCreateInfo, pAllocator: *const VkAllocationCallbacks, pFence: *mut VkFence) -> VkResult;
    vkCreateGraphicsPipelines(device: VkDevice, pipelineCache: VkPipelineCache, createInfoCount: u32, pCreateInfos: *const VkGraphicsPipelineCreateInfo, pAllocator: *const VkAllocationCallbacks, pPipelines: *mut VkPipeline) -> VkResult;
    vkCreateImage(device: VkDevice, pCreateInfo: *const VkImageCreateInfo, pAllocator: *const VkAllocationCallbacks, pImage: *mut VkImage) -> VkResult;
    vkCreateImageView(device: VkDevice, pCreateInfo: *const VkImageViewCreateInfo, pAllocator: *const VkAllocationCallbacks, pView: *mut VkImageView) -> VkResult;
    vkCreatePipelineCache(device: VkDevice, pCreateInfo: *const VkPipelineCacheCreateInfo, pAllocator: *const VkAllocationCallbacks, pPipelineCache: *mut VkPipelineCache) -> VkResult;
    vkCreatePipelineLayout(device: VkDevice, pCreateInfo: *const VkPipelineLayoutCreateInfo, pAllocator: *const VkAllocationCallbacks, pPipelineLayout: *mut VkPipelineLayout) -> VkResult;
    vkCreateQueryPool(device: VkDevice, pCreateInfo: *const VkQueryPoolCreateInfo, pAllocator: *const VkAllocationCallbacks, pQueryPool: *mut VkQueryPool) -> VkResult;
    vkCreateSampler(device: VkDevice, pCreateInfo: *const VkSamplerCreateInfo, pAllocator: *const VkAllocationCallbacks, pSampler: *mut VkSampler) -> VkResult;
    vkCreateSemaphore(device: VkDevice, pCreateInfo: *const VkSemaphoreCreateInfo, pAllocator: *const VkAllocationCallbacks, pSemaphore: *mut VkSemaphore) -> VkResult;
    vkCreateShaderModule(device: VkDevice, pCreateInfo: *const VkShaderModuleCreateInfo, pAllocator: *const VkAllocationCallbacks, pShaderModule: *mut VkShaderModule) -> VkResult;
    vkCreateSwapchainKHR(device: VkDevice, pCreateInfo: *const VkSwapchainCreateInfoKHR, pAllocator: *const VkAllocationCallbacks, pSwapchain: *mut VkSwapchainKHR) -> VkResult;
    vkDestroyAccelerationStructureKHR(device: VkDevice, accelerationStructure: VkAccelerationStructureKHR, pAllocator: *const VkAllocationCallbacks);
    vkDestroyBuffer(device: VkDevice, buffer: VkBuffer, pAllocator: *const VkAllocationCallbacks);
    vkDestroyDescriptorPool(device: VkDevice, descriptorPool: VkDescriptorPool, pAllocator: *const VkAllocationCallbacks);
    vkDestroyDescriptorSetLayout(device: VkDevice, descriptorSetLayout: VkDescriptorSetLayout, pAllocator: *const VkAllocationCallbacks);
    vkDestroyImage(device: VkDevice, image: VkImage, pAllocator: *const VkAllocationCallbacks);
    vkDestroyImageView(device: VkDevice, imageView: VkImageView, pAllocator: *const VkAllocationCallbacks);
    vkDestroyPipeline(device: VkDevice, pipeline: VkPipeline, pAllocator: *const VkAllocationCallbacks);
    vkDestroyPipelineLayout(device: VkDevice, pipelineLayout: VkPipelineLayout, pAllocator: *const VkAllocationCallbacks);
    vkDestroySampler(device: VkDevice, sampler: VkSampler, pAllocator: *const VkAllocationCallbacks);
    vkDestroySemaphore(device: VkDevice, semaphore: VkSemaphore, pAllocator: *const VkAllocationCallbacks);
    vkDestroyShaderModule(device: VkDevice, shaderModule: VkShaderModule, pAllocator: *const VkAllocationCallbacks);
    vkDestroySwapchainKHR(device: VkDevice, swapchain: VkSwapchainKHR, pAllocator: *const VkAllocationCallbacks);
    vkEndCommandBuffer(commandBuffer: VkCommandBuffer) -> VkResult;
    vkFreeMemory(device: VkDevice, memory: VkDeviceMemory, pAllocator: *const VkAllocationCallbacks);
    vkGetAccelerationStructureBuildSizesKHR(device: VkDevice, buildType: VkAccelerationStructureBuildTypeKHR, pBuildInfo: *const VkAccelerationStructureBuildGeometryInfoKHR, pMaxPrimitiveCounts: *const u32, pSizeInfo: *mut VkAccelerationStructureBuildSizesInfoKHR);
    vkGetAccelerationStructureDeviceAddressKHR(device: VkDevice, pInfo: *const VkAccelerationStructureDeviceAddressInfoKHR) -> u64;
    vkGetBufferDeviceAddress(device: VkDevice, pInfo: *const VkBufferDeviceAddressInfo) -> u64;
    vkGetBufferMemoryRequirements(device: VkDevice, buffer: VkBuffer, pMemoryRequirements: *mut VkMemoryRequirements);
    vkGetDeviceQueue(device: VkDevice, queueFamilyIndex: u32, queueIndex: u32, pQueue: *mut VkQueue);
    vkGetImageMemoryRequirements(device: VkDevice, image: VkImage, pMemoryRequirements: *mut VkMemoryRequirements);
    vkGetMemoryWin32HandlePropertiesKHR(device: VkDevice, handleType: VkExternalMemoryHandleTypeFlagBits, handle: *mut c_void, pMemoryWin32HandleProperties: *mut VkMemoryWin32HandlePropertiesKHR) -> VkResult;
    vkGetPipelineCacheData(device: VkDevice, pipelineCache: VkPipelineCache, pDataSize: *mut usize, pData: *mut c_void) -> VkResult;
    vkGetQueryPoolResults(device: VkDevice, queryPool: VkQueryPool, firstQuery: u32, queryCount: u32, dataSize: usize, pData: *mut c_void, stride: u64, flags: VkQueryResultFlags) -> VkResult;
    vkGetSwapchainImagesKHR(device: VkDevice, swapchain: VkSwapchainKHR, pSwapchainImageCount: *mut u32, pSwapchainImages: *mut VkImage) -> VkResult;
    vkImportSemaphoreWin32HandleKHR(device: VkDevice, pImportSemaphoreWin32HandleInfo: *const VkImportSemaphoreWin32HandleInfoKHR) -> VkResult;
    vkMapMemory(device: VkDevice, memory: VkDeviceMemory, offset: u64, size: u64, flags: VkMemoryMapFlags, ppData: *mut *mut c_void) -> VkResult;
    vkQueuePresentKHR(queue: VkQueue, pPresentInfo: *const VkPresentInfoKHR) -> VkResult;
    vkQueueSubmit2(queue: VkQueue, submitCount: u32, pSubmits: *const VkSubmitInfo2, fence: VkFence) -> VkResult;
    vkQueueWaitIdle(queue: VkQueue) -> VkResult;
    vkResetCommandPool(device: VkDevice, commandPool: VkCommandPool, flags: VkCommandPoolResetFlags) -> VkResult;
    vkResetDescriptorPool(device: VkDevice, descriptorPool: VkDescriptorPool, flags: VkDescriptorPoolResetFlags) -> VkResult;
    vkResetFences(device: VkDevice, fenceCount: u32, pFences: *const VkFence) -> VkResult;
    vkUpdateDescriptorSets(device: VkDevice, descriptorWriteCount: u32, pDescriptorWrites: *const VkWriteDescriptorSet, descriptorCopyCount: u32, pDescriptorCopies: *const VkCopyDescriptorSet);
    vkWaitForFences(device: VkDevice, fenceCount: u32, pFences: *const VkFence, waitAll: u32, timeout: u64) -> VkResult;
}
