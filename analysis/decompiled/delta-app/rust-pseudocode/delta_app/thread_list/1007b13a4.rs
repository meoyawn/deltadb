// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::thread_list::ThreadList>::set_thread_children_visible
// Address: 0x1007b13a4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList27set_thread_children_visible(mut a0: *mut (), mut a1: *mut i64, mut a2: u8, mut a3: *mut u64)
{
  let mut v1: *mut *mut i64; // d0 | stack - 0x40 | stack - 0x80 | x8 | x9
  let mut v2: u8; // stack - 0x81 | w2
  let mut v3: *mut i64; // stack - 0x50 | x1
  let mut v4: *mut *mut i64; // stack - 0x40 | x8
  let mut v5: u64; // x21
  let mut v6: i64; // q0 | stack - 0x38 | stack - 0x78 | x8 | x9
  let mut v7: [u8; 16]; // q1 | stack - 0x70
  let mut v8: [u8; 16]; // q0 | stack - 0x60
  let mut v9: *mut u8; // stack - 0x48 | x9
  let mut v10: i64; // stack - 0x38 | x9
  
  v2 = a2; // branch-flip
  if *((a0 as i64 + 0x67c) as *mut u8) & 1 != 0 {
    v1 = *a1 as *mut *mut i64;
    v6 = a1[1];
    v7._0_16_ = *(&mut a1[2] as *mut [u8; 16]);
    v8._0_16_ = *(&mut a1[4] as *mut [u8; 16]);
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCsd3o7nXBhynO_6thread8ThreadIdbNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCs8hsSsqM5tuH_9delta_app(a0 as i64 + 0x2f0,&mut v1);
  }
  else {
    v6 = a0 as i64 + 0x210;
    v5 = *a3;
    v9 = &mut v2;
    v4 = 0xffffffffffffffff as *mut *mut i64;
    v1 = &mut v3;
    v7._0_8_ = &mut v4 as u64;
    v3 = a1;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v5,a0 as i64 + 0x210,0x10776bf22,0x1f,&mut v1,0x109530688);
    if v4 == 0xffffffffffffffff as *mut *mut i64 {
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10952f838); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v4;
    v6 = v10;
    __RNvXNtCsknDSj2gI8Pz_4gpui8executorINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEINtB2_7TaskExtuB1Q_E18detach_and_log_errCs8hsSsqM5tuH_9delta_app(&mut v1,v5,0x109534748);
  }
  __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList15rebuild_threads(a0,a3);
  return;
}
