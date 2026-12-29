// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::model_access_info_banner
// Address: 0x1025fd260; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view24model_access_info_banner(mut a0: *mut [u8; 16], mut a1: u8, mut a2: *mut struct_111) // return-dupe
{
  let mut v1: *mut i64; // x26
  let mut v2: *mut u8; // x9
  let mut v3: *mut i64; // x21 | x26
  let mut v4: u8; // w22
  let mut v5: u8; // w19 | w26
  let mut v6: [u8; 16]; // q1 | ram 0x107e46619 | ram 0x107e4661a | ram 0x107e4661b | ram 0x107e4661c | ram 0x107e4661d | ram 0x107e4661e | ram 0x107e4661f | ram 0x107e46620 | ram 0x107e46621 | ram 0x107e46622 | ram 0x107e46623 | ram 0x107e46624 | ram 0x107e46625 | ram 0x107e46626 | ram 0x107e46627 | ram 0x107e46628
  let mut v7: [u8; 16]; // q1 | ram 0x107e46661 | ram 0x107e46662 | ram 0x107e46663 | ram 0x107e46664 | ram 0x107e46665 | ram 0x107e46666 | ram 0x107e46667 | ram 0x107e46668 | ram 0x107e46669 | ram 0x107e4666a | ram 0x107e4666b | ram 0x107e4666c | ram 0x107e4666d | ram 0x107e4666e | ram 0x107e4666f | ram 0x107e46670
  let mut v8: [u8; 16]; // q0 | ram 0x107e4666b | ram 0x107e4666c | ram 0x107e4666d | ram 0x107e4666e | ram 0x107e4666f | ram 0x107e46670 | ram 0x107e46671 | ram 0x107e46672 | ram 0x107e46673 | ram 0x107e46674 | ram 0x107e46675 | ram 0x107e46676 | ram 0x107e46677 | ram 0x107e46678 | ram 0x107e46679 | ram 0x107e4667a
  let mut v9: [u8; 16]; // q1 | ram 0x107e4668b | ram 0x107e4668c | ram 0x107e4668d | ram 0x107e4668e | ram 0x107e4668f | ram 0x107e46690 | ram 0x107e46691 | ram 0x107e46692 | ram 0x107e46693 | ram 0x107e46694 | ram 0x107e46695 | ram 0x107e46696 | ram 0x107e46697 | ram 0x107e46698 | ram 0x107e46699 | ram 0x107e4669a
  let mut v10: [u8; 16]; // q0 | ram 0x107e46696 | ram 0x107e46697 | ram 0x107e46698 | ram 0x107e46699 | ram 0x107e4669a | ram 0x107e4669b | ram 0x107e4669c | ram 0x107e4669d | ram 0x107e4669e | ram 0x107e4669f | ram 0x107e466a0 | ram 0x107e466a1 | ram 0x107e466a2 | ram 0x107e466a3 | ram 0x107e466a4 | ram 0x107e466a5
  let mut v11: [u8; 16]; // q0 | stack - 0xb8 | stack - 0xc0
  let mut v12: [u8; 16]; // q0 | stack - 0xb8 | stack - 0xc0
  let mut v13: [u8; 16]; // q0 | stack - 0x110 | stack - 0x78 | stack - 0x80
  let mut v14: [u8; 16]; // stack - 0xb8
  let mut v15: u64; // stack - 0xd0
  let mut v16: [u8; 16]; // d0 | q0 | q1 | stack - 0xc8 | stack - 0xd0 | x21 | x23
  let mut v17: u64; // stack - 0xb8
  let mut v18: bool; // tmpzr | zr
  let mut v19: *mut u64; // x0
  let mut v20: i64; // stack - 0xd0 | x23 | x8
  let mut v21: *mut i64; // x19 | x21 | x26 | x28 | x8
  let mut v22: u64; // x20 | x8
  let mut v23: i64; // q0 | x25
  let mut v24: i64; // d0 | stack - 0xc8 | tmp_ldxn | x21 | x27 | x8
  let mut v25: i64; // stack - 0x100 | stack - 0x70 | x8 | x9
  let mut v26: *mut u64; // stack - 0xf8 | x0
  let mut v27: u64; // stack - 0xf0
  let mut v28: u16; // stack - 0xe8
  let mut v29: i64; // stack - 0xc0 | x8
  let mut v30: u64; // d0 | d1 | stack - 0xb0
  let mut v31: u64; // q0 | q1 | stack - 0xa8
  let mut v32: u64; // d1 | stack - 0xa0
  let mut v33: u64; // q1 | stack - 0x98
  let mut v34: u64; // stack - 0x90 | x8
  let mut v35: i64; // d0 | stack - 0x80
  let mut v36: i64; // q0 | stack - 0x78
  let mut v37: i64; // stack - 0x70 | x8 | x9
  
  v16._0_8_ = 0;
  v15 = v16._0_8_;
  v16._0_8_ = 0;
  v16._8_8_ = 1;
  v29 = 0;
  if 2 <= a1 { // branch-flip
    if a1 != 2 { // branch-flip
      if a1 != 3 { // branch-flip
        v16._0_8_ = v15;
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(v16,0,0x2b,1,1);
        v24 = v16._8_8_;
        v20 = v16._0_8_;
        v2 = (v16._8_8_ + v29) as *mut u8;
        v9[0xb] = s_107e465e1[0xb5];
        v9[0xc] = s_107e465e1[0xb6];
        v9[0xd] = s_107e465e1[0xb7];
        v9[0xe] = s_107e465e1[0xb8];
        v9[0xf] = s_107e465e1[0xb9];
        v9[0] = s_107e465e1[0xaa];
        v9[1] = s_107e465e1[0xab];
        v9[2] = s_107e465e1[0xac];
        v9[3] = s_107e465e1[0xad];
        v9[4] = s_107e465e1[0xae];
        v9[5] = s_107e465e1[0xaf];
        v9[6] = s_107e465e1[0xb0];
        v9[7] = s_107e465e1[0xb1];
        v9[8] = s_107e465e1[0xb2];
        v9[9] = s_107e465e1[0xb3];
        v9[10] = s_107e465e1[0xb4];
        *(v2 as *mut u64) = s_107e465e1._154_8_;
        *(&mut v2[8] as *mut u64) = s_107e465e1._162_8_;
        *(&mut v2[0x10] as *mut [u8; 16]) = v9._0_16_;
        v10[5] = s_107e465e1[0xba];
        v10[6] = s_107e465e1[0xbb];
        v10[7] = s_107e465e1[0xbc];
        v10[8] = s_107e465e1[0xbd];
        v10[9] = s_107e465e1[0xbe];
        v10[10] = s_107e465e1[0xbf];
        v10[0xb] = s_107e465e1[0xc0];
        v10[0xc] = s_107e465e1[0xc1];
        v10[0xd] = s_107e465e1[0xc2];
        v10[0xe] = s_107e465e1[0xc3];
        v10[0xf] = s_107e465e1[0xc4];
        v10[0] = s_107e465e1[0xb5];
        v10[1] = s_107e465e1[0xb6];
        v10[2] = s_107e465e1[0xb7];
        v10[3] = s_107e465e1[0xb8];
        v10[4] = s_107e465e1[0xb9];
        *(&mut v2[0x1b] as *mut [u8; 16]) = v10._0_16_;
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v17,v16._8_8_,v29 + 0x2b);
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(v16,0,0x2a,1,1);
        v24 = v16._8_8_;
        v20 = v16._0_8_;
        v2 = (v16._8_8_ + v29) as *mut u8;
        v7[10] = s_107e465e1[0x8a];
        v7[0xb] = s_107e465e1[0x8b];
        v7[0xc] = s_107e465e1[0x8c];
        v7[0xd] = s_107e465e1[0x8d];
        v7[0xe] = s_107e465e1[0x8e];
        v7[0xf] = s_107e465e1[0x8f];
        v7[0] = s_107e465e1[0x80];
        v7[1] = s_107e465e1[0x81];
        v7[2] = s_107e465e1[0x82];
        v7[3] = s_107e465e1[0x83];
        v7[4] = s_107e465e1[0x84];
        v7[5] = s_107e465e1[0x85];
        v7[6] = s_107e465e1[0x86];
        v7[7] = s_107e465e1[0x87];
        v7[8] = s_107e465e1[0x88];
        v7[9] = s_107e465e1[0x89];
        *(v2 as *mut u64) = s_107e465e1._112_8_;
        *(&mut v2[8] as *mut u64) = s_107e465e1._120_8_;
        *(&mut v2[0x10] as *mut [u8; 16]) = v7._0_16_;
        v8[6] = s_107e465e1[0x90];
        v8[7] = s_107e465e1[0x91];
        v8[8] = s_107e465e1[0x92];
        v8[9] = s_107e465e1[0x93];
        v8[10] = s_107e465e1[0x94];
        v8[0xb] = s_107e465e1[0x95];
        v8[0xc] = s_107e465e1[0x96];
        v8[0xd] = s_107e465e1[0x97];
        v8[0xe] = s_107e465e1[0x98];
        v8[0xf] = s_107e465e1[0x99];
        v8[0] = s_107e465e1[0x8a];
        v8[1] = s_107e465e1[0x8b];
        v8[2] = s_107e465e1[0x8c];
        v8[3] = s_107e465e1[0x8d];
        v8[4] = s_107e465e1[0x8e];
        v8[5] = s_107e465e1[0x8f];
        *(&mut v2[0x1a] as *mut [u8; 16]) = v8._0_16_;
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v17,v16._8_8_,v29 + 0x2a);
      }
    }
    else {
      v16._0_8_ = v15;
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(v16,0,0x23,1,1);
      v24 = v16._8_8_;
      v20 = v16._0_8_;
      v2 = (v16._8_8_ + v29) as *mut u8;
      v2[0x1f] = b'n';
      v2[0x20] = b'g';
      v2[0x21] = b'e';
      v2[0x22] = b's';
      *(v2 as *mut [u8; 16]) = s_107e465e1._77_16_;
      *(&mut v2[0x10] as *mut [u8; 16]) = s_107e465e1._93_16_;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v17,v16._8_8_,v29 + 0x23);
    }
  }
  else if a1 != 0 { // branch-flip
    v16._0_8_ = v15;
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(v16,0,0x25,1,1);
    v24 = v16._8_8_;
    v20 = v16._0_8_;
    v2 = (v16._8_8_ + v29) as *mut u8;
    v6[0xd] = s_107e465e1[0x45];
    v6[0xe] = s_107e465e1[0x46];
    v6[0xf] = s_107e465e1[0x47];
    v6[0] = s_107e465e1[0x38];
    v6[1] = s_107e465e1[0x39];
    v6[2] = s_107e465e1[0x3a];
    v6[3] = s_107e465e1[0x3b];
    v6[4] = s_107e465e1[0x3c];
    v6[5] = s_107e465e1[0x3d];
    v6[6] = s_107e465e1[0x3e];
    v6[7] = s_107e465e1[0x3f];
    v6[8] = s_107e465e1[0x40];
    v6[9] = s_107e465e1[0x41];
    v6[10] = s_107e465e1[0x42];
    v6[0xb] = s_107e465e1[0x43];
    v6[0xc] = s_107e465e1[0x44];
    *(v2 as *mut [u8; 16]) = s_107e465e1._40_16_;
    *(&mut v2[0x10] as *mut [u8; 16]) = v6._0_16_;
    *(&mut v2[0x1d] as *mut u64) = CONCAT53(s_107e465e1._72_5_,s_107e465e1._69_3_);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v17,v16._8_8_,v29 + 0x25);
  }
  else {
    v16._0_8_ = v15;
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(v16,0,0x28,1,1);
    v24 = v16._8_8_;
    v20 = v16._0_8_;
    v2 = (v16._8_8_ + v29) as *mut u8;
    *(v2 as *mut [u8; 16]) = s_107e465e1._0_16_;
    *(&mut v2[0x10] as *mut [u8; 16]) = s_107e465e1._16_16_;
    *(&mut v2[0x20] as *mut u64) = s_107e465e1._32_8_;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v17,v16._8_8_,v29 + 0x28);
  }
  if v20 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v20,1);
  }
  v16._0_16_ = ZEXT816(8) << 0x40;
  v29 = 0;
  v20 = (*a2).field_0x28;
  v24 = (*a2).field_0x18;
  v23 = (*a2).field_0x20;
  *(a0[2] as *mut u64) = v30;
  *(&mut a0[2][8] as *mut u64) = v31;
  *(a0[3] as *mut i64) = v24;
  *(&mut a0[3][8] as *mut i64) = v23;
  *(a0[4] as *mut i64) = v20;
  v14._8_8_ = 0;
  v14._0_8_ = v17;
  v20 = (*a2).field_0x0;
  v3 = (*a2).field_0x8;
  v24 = (*a2).field_0x10;
  *a0 = v16._0_16_;
  a0[1] = v14._0_16_ << 0x40;
  v21 = v3;
  if v24 != 0 {
    v21 = &mut v3[7];
    v23 = *v3;
    if v23 != -2 {
      v4 = (*a2).field_0x30;
      v5 = *(&mut v3[6] as *mut u8);
      v35 = v3[3];
      v36 = v3[4];
      v37 = v3[5];
      v16._0_16_ = *(&mut v3[1] as *mut [u8; 16]);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
      if v19 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *v19 = 1;
      v19[1] = 1;
      v19[2] = v23;
      v19[3] = v16._0_8_;
      v19[4] = v16._8_8_;
      *(&mut v19[5] as *mut u8) = a1;
      *((v19 as i64 + 0x29) as *mut u8) = v4;
      *((v19 as i64 + 0x2a) as *mut u8) = v5;
      v13._8_8_ = v36;
      v13._0_8_ = v35;
      v25 = v37;
      v26 = v19;
      v27 = 0x1096589d8;
      v28 = 1;
      __RNvMs0_NtCs5yj3heXl1W2_12delta_common11info_bannerNtB5_10InfoBanner6action(v16,a0,v13);
      *(a0[2] as *mut u64) = v30;
      *(&mut a0[2][8] as *mut u64) = v31;
      *(a0[3] as *mut u64) = v32;
      *(&mut a0[3][8] as *mut u64) = v33;
      *(a0[4] as *mut u64) = v34;
      v11._8_8_ = v17;
      v11._0_8_ = v29;
      *a0 = v16._0_16_;
      a0[1] = v11._0_16_;
      if v24 != 1 {
        v21 = &mut v3[0xe];
        loop {
          v23 = v21[-7];
          if v23 == -2 {
            /* kuna: unstructured goto to label_1025fd46c */ panic!("kuna: unstructured goto to label_1025fd46c");
          }
          v5 = *(&mut v21[-1] as *mut u8);
          v35 = v21[-4];
          v36 = v21[-3];
          v37 = v21[-2];
          v16._0_16_ = *(&mut v21[-6] as *mut [u8; 16]);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
          if v19 == core::ptr::null_mut__ {
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
          }
          v1 = &mut v21[7];
          *v19 = 1;
          v19[1] = 1;
          v19[2] = v23;
          v19[3] = v16._0_8_;
          v19[4] = v16._8_8_;
          *(&mut v19[5] as *mut u8) = a1;
          *((v19 as i64 + 0x29) as *mut u8) = v4;
          *((v19 as i64 + 0x2a) as *mut u8) = v5;
          v13._8_8_ = v36;
          v13._0_8_ = v35;
          v25 = v37;
          v26 = v19;
          v27 = 0x1096589d8;
          v28 = CONCAT11(v28._1_1_,2);
          __RNvMs0_NtCs5yj3heXl1W2_12delta_common11info_bannerNtB5_10InfoBanner6action(v16,a0,v13);
          *(a0[2] as *mut u64) = v30;
          *(&mut a0[2][8] as *mut u64) = v31;
          *(a0[3] as *mut u64) = v32;
          *(&mut a0[3][8] as *mut u64) = v33;
          *(a0[4] as *mut u64) = v34;
          v12._8_8_ = v17;
          v12._0_8_ = v29;
          *a0 = v16._0_16_;
          a0[1] = v12._0_16_;
          v18 = v21 != &mut v3[v24 * 7];
          v21 = v1;
          if !(v18) {
            break;
          }
        }
      }
      /* kuna: unstructured goto to label_1025fd664 */ panic!("kuna: unstructured goto to label_1025fd664");
    }
  }
// label_1025fd46c:
  v22 = &mut v3[v24 * 7] as i64 - v21 as i64;
  if v22 != 0 {
    v22 /= 0x38;
    v21 = &mut v21[4];
    loop {
      if 0x19 <= *(&mut v21[-1] as *mut u8) {
        v24 = *(*v21 as *mut i64);
        *(*v21 as *mut i64) = v24 + -1;
        LORelease();
        if v24 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v21);
        }
      }
      if 1 <= v21[-4] {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21[-3],v21[-4],1);
      }
      v21 = &mut v21[7];
      v22 -= 1;
      if !(v22 != 0) {
        break;
      }
    }
  }
// label_1025fd664:
  if v20 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v20 * 0x38,8);
  return;
}
