// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::MountEvents>::subscribe
// Address: 0x102f304d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsd_Cs22YO9kUvf1T_14worktree_mountNtB5_11MountEvents9subscribe(mut a0: *mut ()) -> u64
{
  let mut v1: u8; // w24
  let mut v2: *mut u64; // stack - 0x60 | x22
  let mut v3: u32; // w24
  let mut v4: i64; // x25
  let mut v5: [u8; 16]; // x1:x0
  let mut v6: u8; // stack - 0x58 | w24
  
  v5 = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundedNtCs22YO9kUvf1T_14worktree_mount18WorktreeMountEventEBQ_();
  if *((a0 as i64 + 0x10) as *mut i64) != 0 { // branch-flip
    __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
    if dat_109a3e160 & 0x7fffffffffffffff == 0 {
      /* kuna: unstructured goto to label_102f30528 */ panic!("kuna: unstructured goto to label_102f30528");
    }
// label_102f305bc:
    v3 = __RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path() ^ 1;
    v1 = v3 as u8;
    if *((a0 as i64 + 0x18) as *mut u8) != b'\0' {
      /* kuna: unstructured goto to label_102f305cc */ panic!("kuna: unstructured goto to label_102f305cc");
    }
// label_102f30534:
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtCs22YO9kUvf1T_14worktree_mount18WorktreeMountEventEE6retainNCNvMsd_B1D_NtB1D_11MountEvents9subscribe0EB1D_(a0 as i64 + 0x20);
    v4 = *((a0 as i64 + 0x30) as *mut i64);
    if v4 == *((a0 as i64 + 0x20) as *mut i64) {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtCs22YO9kUvf1T_14worktree_mount18WorktreeMountEventEE8grow_oneB1K_(a0 as i64 + 0x20);
    }
    *((*((a0 as i64 + 0x28) as *mut i64) + v4 * 8) as *mut i64) = SUB168(v5,0);
    *((a0 as i64 + 0x30) as *mut i64) = v4 + 1;
    if (v3 & 1 != 0 || (dat_109a3e160 & 0x7fffffffffffffff == 0)) {
      __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*((a0 as i64 + 0x10) as *mut u64)); // return-dupe
      return SUB168(v5,8);
    }
  }
  else {
    __RINvMNtNtNtCs82bWklYMk3w_3std3sys4sync8once_boxINtB3_7OnceBoxNtNtNtNtNtB7_3pal4unix4sync5mutex5MutexE10initializeNCNvMNtNtB5_5mutex7pthreadNtB1S_5Mutex3get0ECs22YO9kUvf1T_14worktree_mount(a0 as i64 + 0x10);
    __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex4lock();
    if dat_109a3e160 & 0x7fffffffffffffff != 0 {
      /* kuna: unstructured goto to label_102f305bc */ panic!("kuna: unstructured goto to label_102f305bc");
    }
// label_102f30528:
    v3 = 0;
    v1 = 0;
    if *((a0 as i64 + 0x18) as *mut u8) == b'\0' {
      /* kuna: unstructured goto to label_102f30534 */ panic!("kuna: unstructured goto to label_102f30534");
    }
// label_102f305cc:
    v6 = v1;
    v2 = (a0 as i64 + 0x10) as *mut u64;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x2b,&mut v2,0x10967f950,0x10967fa50);
  }
  if __RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path() & 1 == 0 {
    *((a0 as i64 + 0x18) as *mut u8) = 1;
  }
  __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*((a0 as i64 + 0x10) as *mut u64));
  return SUB168(v5,8);
}
