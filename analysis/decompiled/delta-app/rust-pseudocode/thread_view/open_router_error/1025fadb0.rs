// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::open_router_error
// Address: 0x1025fadb0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view17open_router_error(mut a0: *mut u64, mut a1: *mut u64) // return-dupe x4
{
  let mut v1: *mut i64; // x9
  let mut v2: [u8; 16]; // q0 | ram 0x109636598 | stack - 0x68 | stack - 0x70 | w8 | x19 | x20 | x22 | x8
  let mut v3: u64; // stack - 0x68 | stack - 0x70 | tmp_ldxn | x19 | x8 | x9
  let mut v4: *mut u64; // x1 | x21
  let mut v5: u64; // x0 | x10 | x8
  let mut v6: i64; // x9
  let mut v7: u64; // x9
  let mut v8: *mut u64; // stack - 0x60 | x20
  let mut v9: *mut u64; // stack - 0x60 | x1 | x21
  let mut v10: *mut u64; // x22
  let mut v11: *mut u64; // stack - 0x60 | x1 | x19 | x23
  let mut v12: [u8; 16]; // x1:x0
  let mut v13: *mut u64; // ram 0x1096365a8 | stack - 0x60 | x20 | x21 | x23 | x8
  
  v5 = *a1;
  v3 = 0;
  if 0x19 <= v5 {
    v3 = v5 - 0x19;
  }
  if ((v3 - 2) as u64) <= 4 {
// label_1025fade4:
    *a0 = 0xffffffffffffffff;
    return;
  }
  v11 = a1;
  if v3 != 0 {
    v11 = a1[1] as *mut u64;
    v5 = *v11;
  }
  if 0xf <= v5 {
    /* kuna: unstructured goto to label_1025fade4 */ panic!("kuna: unstructured goto to label_1025fade4");
  }
  v2._0_16_ = dat_109636598;
  v13 = dat_1096365a8;
  v5 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v11[10],v2);
  if v5 & 1 == 0 {
    if 0x19 <= v2[0] {
      v3 = *(v2._8_8_ as *mut i64);
      *(v2._8_8_ as *mut i64) = v3 + -1;
      LORelease();
      if v3 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v2 as u64 | 8);
      }
    }
// label_1025fadec:
    *a0 = 0xffffffffffffffff;
    return;
  }
  if 0x19 <= v2[0] {
    v3 = *(v2._8_8_ as *mut i64);
    *(v2._8_8_ as *mut i64) = v3 + -1;
    LORelease();
    if v3 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v2 as u64 | 8);
    }
  }
  __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError26provider_rejection_message(v2,a1);
  if v2._0_8_ == -2 {
    /* kuna: unstructured goto to label_1025fadec */ panic!("kuna: unstructured goto to label_1025fadec");
  }
  v9 = v13;
  v10 = v2._8_8_ as *mut u64;
  if v2._0_8_ != -1 { // branch-flip
    v3 = v2._0_8_;
    v8 = v2._8_8_ as *mut u64;
  }
  else {
    __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs8IpwkmZUuEM_11thread_view(v2,v13,0,1,1);
    v3 = v2._8_8_;
    if v2._0_8_ == 1 {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v2._8_8_,v13);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,v13); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v8 = v13;
    if v9 != core::ptr::null_mut__ {
      memcpy(v13,v10,v9 as u64);
    }
  }
  v6 = *v11 - (*v11 != 0) as u64;
  if v6 != 5 { // branch-flip
    if v6 == 6 {
      v12 = __RNvCs8IpwkmZUuEM_11thread_view28open_router_key_settings_url(v8,v9);
      v4 = SUB168(v12,8);
      if SUB168(v12,0) != core::ptr::null_mut__ { // branch-flip
        __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs8IpwkmZUuEM_11thread_view(v2,v4,0,1,1);
        v10 = v2._8_8_ as *mut u64;
        if v2._0_4_ & 1 != 0 {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,v13);
        }
        v11 = v13;
        v9 = v4;
        if v4 != core::ptr::null_mut__ {
          memcpy(v13,SUB168(v12,0),v4 as u64);
        }
      }
      else {
        v10 = 0xffffffffffffffff as *mut u64;
      }
      *a0 = 0;
      a0[1] = v10 as u64;
      a0[2] = v11 as u64;
      a0[3] = v9 as u64;
      /* kuna: unstructured goto to label_1025fb168 */ panic!("kuna: unstructured goto to label_1025fb168");
    }
  }
  else if v11[5] != 0xffffffffffffffff {
    v1 = v11[6] as *mut i64;
    v5 = v11[7];
    if v5 != 0xf { // branch-flip
      if v5 != 9 { // branch-flip
        if (v5 != 3 || (*(v1 as *mut i16) != 0x3034 || *((v1 as i64 + 2) as *mut u8) != b'4')) {
          /* kuna: unstructured goto to label_1025fb160 */ panic!("kuna: unstructured goto to label_1025fb160");
        }
// label_1025fb024:
        if (0x13 as *mut u64) <= v9 {
          if (*v8 == 0x6f70646e65206f4e && v8[1] == 0x756f662073746e69) && *((v8 as i64 + 0xb) as *mut i64) == 0x20646e756f662073 {
// label_1025fb180:
            a0[2] = v8 as u64;
            a0[3] = v9 as u64;
            v7 = 1;
            /* kuna: unstructured goto to label_1025fadec */ panic!("kuna: unstructured goto to label_1025fadec");
          }
          if (0x23 as *mut u64) <= v9 {
            if (((*v8 == 0x776f6c6c61206f4e && v8[1] == 0x69766f7270206465) && v8[2] == 0x6572612073726564) && v8[3] == 0x62616c6961766120) && *((v8 as i64 + 0x1b) as *mut i64) == 0x20656c62616c6961 {
              /* kuna: unstructured goto to label_1025fb180 */ panic!("kuna: unstructured goto to label_1025fb180");
            }
          }
        }
        if v5 != 9 {
          /* kuna: unstructured goto to label_1025fb160 */ panic!("kuna: unstructured goto to label_1025fb160");
        }
      }
      else if *v1 == 0x6e756f665f746f6e && *(&mut v1[1] as *mut u8) == b'd' {
        /* kuna: unstructured goto to label_1025fb024 */ panic!("kuna: unstructured goto to label_1025fb024");
      }
      if *v1 != 0x6e756f665f746f6e || *(&mut v1[1] as *mut u8) != b'd' {
        /* kuna: unstructured goto to label_1025fb160 */ panic!("kuna: unstructured goto to label_1025fb160");
      }
    }
    else if *v1 != 0x6f6e5f6567616d69 || *((v1 as i64 + 7) as *mut i64) != 0x646e756f665f746f {
      /* kuna: unstructured goto to label_1025fb160 */ panic!("kuna: unstructured goto to label_1025fb160");
    }
    a0[2] = v8 as u64;
    a0[3] = v9 as u64;
    v7 = 2;
// label_1025fadec:
    *a0 = v7;
    a0[1] = v3;
    return;
  }
// label_1025fb160:
  *a0 = 0xffffffffffffffff;
// label_1025fb168:
  if v3 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v3,1);
  return;
}
