// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x0000000100017ea0; symbol: delta::parent_process_id

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta17parent_process_id(mut a0: *mut struct_0) // return-dupe x2
{
  let mut v1: i64; // stack - 0x158 | x8
  let mut v2: [u32; 12]; // stack - 0x60 | w20
  let mut v3: [u8; 112]; // stack - 0xd0
  let mut v4: [u8; 56]; // stack - 0x110
  let mut v5: [*mut i64; 4]; // stack - 0x130 | x8
  let mut v6: u64; // x0 | x20
  let mut v7: i64; // tmp_ldxn | x0 | x8
  let mut v8: u32; // w8
  let mut v9: u64; // stack - 0x150
  let mut v10: i32; // stack - 0xd8 | w8
  
  v6 = __RNvNtCs82bWklYMk3w_3std7process2id();
  __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System3new(&mut v1);
  v2[0] = v6 as u32;
  __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System17refresh_processes(&mut v1,v2,1,1);
  v7 = __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System7process(&mut v1,v6);
  if (v7 != 0 && (*((v7 + 0x90) as *mut i32) == 1)) {
    v8 = 0;
    (*a0).field_0x4 = *((v7 + 0x94) as *mut u32);
  }
  else {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v2);
    (*a0).field_0x8 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs40CL2fjZNU_5delta(_could_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0x3e,v2);
    v8 = 1;
  }
  (*a0).field_0x0 = v8;
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3PidNtBR_7ProcessEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v3);
  if v10 != -2 { // branch-flip
    __RNvXs_NtNtNtNtCsjlhNuRGinmV_7sysinfo4unix5apple5macos6systemNtB4_20ProcessorCpuLoadInfoNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v4);
    v7 = *v5[0];
    *v5[0] = v7 + -1;
    LORelease();
  }
  else {
    v7 = *v5[0];
    *v5[0] = v7 + -1;
    LORelease();
  }
  if v7 != 1 { // branch-flip
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3CpuENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&mut v1);
    if v1 == 0 {
      return;
    }
  }
  else {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCsjlhNuRGinmV_7sysinfo4unix5apple3cpu7CpuDataE9drop_slowBO_(v5);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3CpuENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&mut v1);
    if v1 == 0 {
      return;
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v1 * 0x60,8);
  return;
}
