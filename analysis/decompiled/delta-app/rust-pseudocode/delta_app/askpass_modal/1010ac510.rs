// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::askpass_modal::AskPassModal>::submit
// Address: 0x1010ac510; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app13askpass_modalNtB2_12AskPassModal6submit(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: u64)
{
  let mut v1: u8; // tmp_ldwn | w8
  let mut v2: i64; // stack - 0x90 | x8
  let mut v3: *mut i64; // stack - 0x50 | x1 | x21 | x8
  let mut v4: [u8; 16]; // stack - 0x70
  let mut v5: [u8; 8]; // stack - 0x88
  let mut v6: *mut i64; // stack - 0x98 | x21 | x8
  let mut v7: i64; // tmp_ldxn | x8
  let mut v8: *mut i64; // stack - 0x50 | stack - 0x98 | x21
  let mut v9: u8; // wzr
  let mut v10: [u8; 16]; // q1 | stack - 0x80
  let mut v11: [u8; 16]; // q1 | stack - 0x60 | stack - 0x80
  let mut v12: u64; // stack - 0x48
  
  v8 = *((a0 as i64 + 0x50) as *mut *mut i64);
  *((a0 as i64 + 0x50) as *mut u64) = 0;
  if v8 == core::ptr::null_mut__ {
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view19git_worktree_picker17GitWorktreePickerE4emitNtNtBa_6window12DismissEventEBZ_(a3); // return-dupe
    return;
  }
  v6 = v8;
  __RNvXs_NtCskcXK4d23cXF_7askpass18encrypted_passwordNtB4_17EncryptedPasswordINtNtCs8Mbv00yxnRz_4core7convert7TryFromReE8try_from(&mut v2,a1,a2);
  if v2 != -1 {
    v11._0_16_ = v10._0_16_;
    __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderNtNtCskcXK4d23cXF_7askpass18encrypted_password17EncryptedPasswordE4sendCs8hsSsqM5tuH_9delta_app(&mut v3,v8,v4);
    if (v3 != 0xffffffffffffffff as *mut i64 && (__RNvXNtCskcXK4d23cXF_7askpass18encrypted_passwordNtB2_17EncryptedPasswordNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3), v3 != core::ptr::null_mut__)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v3,1);
    }
    if v2 == -1 {
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v5);
    }
    *((a0 as i64 + 0x50) as *mut u64) = 0;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view19git_worktree_picker17GitWorktreePickerE4emitNtNtBa_6window12DismissEventEBZ_(a3);
    return;
  }
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v5);
  *(&mut v8[0xd] as *mut u8) = 1;
  LOAcquire();
  v1 = *(&mut v8[9] as *mut u8);
  *(&mut v8[9] as *mut u8) = 0x1;
  LORelease();
  if v1 == b'\0' {
    v7 = v8[7];
    v8[7] = 0;
    *(&mut v8[9] as *mut u8) = v9;
    if v7 != 0 {
      (**((v7 + 8) as *mut *mut *const ()))(v8[8]);
    }
  }
  LOAcquire();
  v1 = *(&mut v8[0xc] as *mut u8);
  *(&mut v8[0xc] as *mut u8) = 0x1;
  LORelease();
  if v1 != b'\0' { // branch-flip
    v7 = *v6;
    *v6 = v7 + -1;
    LORelease();
    if v7 != 1 {
      /* kuna: unstructured goto to label_1010ac628 */ panic!("kuna: unstructured goto to label_1010ac628");
    }
// label_1010ac668:
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerNtNtCskcXK4d23cXF_7askpass18encrypted_password17EncryptedPasswordEE9drop_slowB1y_(&mut v6);
    v8 = *((a0 as i64 + 0x50) as *mut *mut i64);
    *((a0 as i64 + 0x50) as *mut u64) = 0;
  }
  else {
    v7 = v8[10];
    v8[10] = 0;
    if v7 != 0 {
      (**((v7 + 0x18) as *mut *mut *const ()))(v8[0xb]);
    }
    *(&mut v8[0xc] as *mut u8) = v9;
    v7 = *v6;
    *v6 = v7 + -1;
    LORelease();
    if v7 == 1 {
      /* kuna: unstructured goto to label_1010ac668 */ panic!("kuna: unstructured goto to label_1010ac668");
    }
// label_1010ac628:
    v8 = *((a0 as i64 + 0x50) as *mut *mut i64);
    *((a0 as i64 + 0x50) as *mut u64) = 0;
  }
  v3 = v8;
  if v8 != core::ptr::null_mut__ {
    *(&mut v8[0xd] as *mut u8) = 1;
    LOAcquire();
    v1 = *(&mut v8[9] as *mut u8);
    *(&mut v8[9] as *mut u8) = 0x1;
    LORelease();
    if v1 == b'\0' {
      v7 = v8[7];
      v8[7] = 0;
      *(&mut v8[9] as *mut u8) = v9;
      if v7 != 0 {
        (**((v7 + 8) as *mut *mut *const ()))(v8[8]);
      }
    }
    LOAcquire();
    v1 = *(&mut v8[0xc] as *mut u8);
    *(&mut v8[0xc] as *mut u8) = 0x1;
    LORelease();
    if v1 == b'\0' {
      v7 = v8[10];
      v8[10] = 0;
      if v7 != 0 {
        (**((v7 + 0x18) as *mut *mut *const ()))(v8[0xb]);
      }
      *(&mut v8[0xc] as *mut u8) = v9;
    }
    v7 = *v3;
    *v3 = v7 + -1;
    LORelease();
    if v7 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerNtNtCskcXK4d23cXF_7askpass18encrypted_password17EncryptedPasswordEE9drop_slowB1y_(&mut v3);
    }
  }
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view19git_worktree_picker17GitWorktreePickerE4emitNtNtBa_6window12DismissEventEBZ_(a3);
  return;
}
