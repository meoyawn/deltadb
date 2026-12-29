// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::connection::Connection<acp_client::agent_connections::ForegroundWork>>::enqueue
// Address: 0x102098e34; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client10connectionINtB2_10ConnectionNtNtB4_17agent_connections14ForegroundWorkE7enqueueCskBvt0J3yUNa_11acp_harness(mut a0: *mut u64, mut a1: *mut (), mut a2: u64, mut a3: *mut u64)
{
  let mut v1: u64; // x10
  let mut v2: u64; // x12 | x9
  let mut v3: bool; // tmp
  let mut v4: i64; // tmp_ldxn | x8
  let mut v5: *mut u64; // tmp_stxn | x0
  let mut v6: i64; // x12 | x9
  let mut v7: i64; // x22
  
  v7 = *((a1 as i64 + 0x10) as *mut i64);
  if v7 != 0 {
    v6 = *((v7 + 0x20) as *mut u64);
    while v6 <= -1 {
      if (v6 ^ 0xffffffffffffffff) & 0x7fffffffffffffff == 0 {
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_buffer_space_exhausted__sending_this_messages_would_overflow_the_stateCLAUDE_mdCLAUDE_local_mdAGENTS_md_claude_CLAUDE_mdsessionUpdateadditional_directoriesMCP_transport_,0x46,0x10960b170);
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
      }
      v1 = v6 + 1;
      v2 = *((v7 + 0x20) as *mut u64);
      v3 = v2 == v6;
      v6 = v2;
      if v3 {
        *((v7 + 0x20) as *mut u64) = v1 | 0x8000000000000000;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut u64;
        if v5 != core::ptr::null_mut__ {
          *v5 = a2;
          v5[1] = a3 as u64;
          v5[2] = 0;
          LOAcquire();
          v4 = *((v7 + 0x10) as *mut i64);
          *((v7 + 0x10) as *mut i64) = v5 as i64;
          LORelease();
          *((v4 + 0x10) as *mut *mut u64) = v5;
          __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v7 + 0x30);
          *a0 = 0xffffffffffffffff;
          return;
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
      }
    }
  }
  if *a3 as *mut *const () != core::ptr::null_mut__ {
    (*(*a3 as *mut *const ()))(a2);
  }
  if a3[1] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2,a3[1],a3[2]);
  }
  *a0 = 0x800000000000000a;
  return;
}
