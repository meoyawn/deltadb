// Kuna v1.906 recovered Rust pseudocode. This is not original or guaranteed compilable Rust.
// Target Mach-O SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Saved worker stream: analysis/full-app/aborted-all-job-snapshot/chunk3.res

// BEGIN 0x1038b67fc frame_offset=4613 frame_length=4174 frame_sha256=611432168c38b131c5c9800391a42429a9da4647cf7a25b2291dd02b80c9f67e
// demangled: "<delta_common::thread_scenario::rendering::Populator>::append_next"
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtNtCs5yj3heXl1W2_12delta_common15thread_scenario9renderingNtB2_9Populator11append_next(mut a0: *mut (), mut a1: u64) -> [u8; 16]
{
  let mut v1: u64; // x1 | x21
  let mut v2: u16; // tmp
  let mut v3: [u8; 16]; // x1 | x21
  let mut v4: i64; // x8
  let mut v5: i64; // x8 | x9
  
  v1 = *((a0 as i64 + 0x68) as *mut u64);
  if v1 < *((*((a0 as i64 + 0x60) as *mut i64) + 0x10) as *mut u64) {
    (*dat_1099fcff8)();
    v5 = *((v4 + 8) as *mut i64);
    *((a0 as i64 + 0x68) as *mut u64) = v1 + 1;
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread3len(a1);
    v5 = *((v5 + v1 * 0x40) as *mut i64);
    if 0 <= v5 {
      v5 = 6;
    }
    v2 = *((v5 * 2 + 0x108268250) as *mut u16);
    return (*((v2 as u64 * 4 + 0x1038b6954) as *mut *const ()))(); // jump-as-call
  }
  v3._8_8_ = 0;
  v3._0_8_ = v1;
  return v3._0_16_ << 0x40;
}
// END 0x1038b67fc

// BEGIN 0x100501b60 frame_offset=23197 frame_length=1616 frame_sha256=85c3119885a4ff042a56a2a6ab02356c41d3976261d7af7458b34e58b3f3819d
// demangled: "<delta_ipc::IpcCommand as serde_core::ser::Serialize>::serialize::<&mut serde_json::ser::Serializer<&mut alloc::vec::Vec<u8>>>"
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvXNvCslVgUnQAawMN_9delta_ipcsb_1__NtB5_10IpcCommandNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEEECs8hsSsqM5tuH_9delta_app(mut a0: *mut i64)
{
  let mut v1: i64; // x8 | x9
  
  v1 = *a0;
  if 0 <= v1 {
    v1 = 0x19;
  }
  (*((*((v1 * 2 + 0x10774f460) as *mut u16) as u64 * 4 + 0x100501bac) as *mut *const ()))(); // jump-as-call
  return;
}
// END 0x100501b60

