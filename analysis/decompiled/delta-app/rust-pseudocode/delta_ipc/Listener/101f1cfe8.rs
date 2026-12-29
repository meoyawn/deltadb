// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_ipc::Listener>::acceptor
// Address: 0x101f1cfe8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs6_CslVgUnQAawMN_9delta_ipcNtB5_8Listener8acceptor(mut a0: *mut struct_64, mut a1: *mut ())
{
  let mut v1: u32; // stack - 0x30 | w8
  let mut v2: u32; // stack - 0x2c | w9
  let mut v3: u64; // stack - 0x28 | x8
  
  if *((a1 as i64 + 0x1c) as *mut i32) == -1 {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x107de2e52,0x2a,0x1095fe528); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  __RNvMs2_NtCs82bWklYMk3w_3std2fsNtB5_4File9try_clone(&mut v1,(a1 as i64 + 0x1c) as *mut i32);
  if v1 & 1 != 0 {
    (*a0).field_0x8 = v3;
    (*a0).field_0x0 = 1;
    return;
  }
  (*a0).field_0x0 = 0;
  (*a0).field_0x4 = v2;
  return;
}
