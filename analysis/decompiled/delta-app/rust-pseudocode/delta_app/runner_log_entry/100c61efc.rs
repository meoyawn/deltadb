// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::runner_log_entry
// Address: 0x100c61efc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8hsSsqM5tuH_9delta_app16runner_log_entry(mut a0: *mut [u8; 16], mut a1: *mut struct_36)
{
  let mut v1: [u8; 16]; // q1 | ram 0x107809517 | ram 0x107809526
  let mut v2: [u8; 16]; // q0 | ram 0x107809526 | ram 0x107809527
  let mut v3: [u8; 16]; // q0 | q1 | stack - 0xe0 | x1 | x8
  let mut v4: i32; // stack - 0x5c | w0
  let mut v5: *mut u8; // sp | stack - 0x70
  let mut v6: [u8; 16]; // q0 | stack - 0x88 | stack - 0x90 | x0 | x20 | x21
  let mut v7: i32; // w0 | w8
  let mut v8: u64; // stack - 0x90 | x0 | x20 | x21
  let mut v9: u64; // x1
  let mut v10: i64; // x21 | x22 | x24
  let mut v11: i64; // x20 | x21 | x8
  let mut v12: u64; // x22
  let mut v13: i64; // x21 | x24 | x25
  let mut v14: [u8; 16]; // q0 | q1 | stack - 0xd0 | x0 | x2
  let mut v15: u64; // d0 | stack - 0xc0
  let mut v16: u64; // q0 | stack - 0xb8
  let mut v17: u64; // d1 | stack - 0xb0
  let mut v18: u64; // q1 | stack - 0xa8
  let mut v19: u64; // stack - 0xa0 | x8
  let mut v20: u64; // stack - 0x80 | x8
  let mut v21: *mut *const (); // stack - 0x68
  let mut v22: i32; // stack - 0x58 | w9
  let mut v23: i32; // stack - 0x54 | w8
  
  v7 = (*a1).field_0x0;
  if 3 <= v7 { // branch-flip
    if 5 <= v7 { // branch-flip
      if v7 != 5 { // branch-flip
        v3._0_16_ = *((*a1).field_0x8 as *mut [u8; 16]);
        v14._0_16_ = *(&mut (*a1).field_0x8[0x10] as *mut [u8; 16]);
        v21 = __RNvXs_NtNtCs4z3ic4TTpvl_5bytes3fmt5debugNtNtB8_5bytes5BytesNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
        v5 = v3;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x109362a71,&mut v5);
        __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&mut v4);
        (**((v3._0_8_ + 0x20) as *mut *mut *const ()))(v14._8_8_,v3._8_8_,v14._0_8_);
        v8 = 0x107809536;
        v12 = 2;
        v9 = 0xb;
      }
      else {
        v6._0_16_ = *((*a1).field_0x8 as *mut [u8; 16]);
        v20 = *(&mut (*a1).field_0x8[0x10] as *mut u64);
        __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&mut v4);
        v8 = 0x107809536;
        v12 = 1;
        v9 = 0xb;
      }
    }
    else if v7 != 3 { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6._8_8_ = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2f,1) as *mut u64;
      if v6._8_8_ == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2f); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v1[0xf] = dat_107809526;
      v1._0_15_ = dat_107809517;
      *v6._8_8_ = dat_107809507;
      v6._8_8_[1] = dat_10780950f;
      *(&mut v6._8_8_[2] as *mut [u8; 16]) = v1._0_16_;
      v2._1_15_ = dat_107809527;
      v2[0] = dat_107809526;
      *((v6._8_8_ as i64 + 0x1f) as *mut [u8; 16]) = v2._0_16_;
      v6._0_8_ = 0x2f;
      v20 = 0x2f;
      __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&mut v4);
      v8 = 0x107809501;
      v12 = 2;
      v9 = 6;
    }
    else {
      v6._0_16_ = *(&mut (*a1).field_0x8[8] as *mut [u8; 16]);
      v20 = (*a1).field_0x20;
      v10 = *((*a1).field_0x8 as *mut i64) % 1000;
      v11 = (v10 >> 0x3f) + *((*a1).field_0x8 as *mut i64) / 1000;
      v13 = v11 % 0x15180;
      v11 = (v13 >> 0x3f) + v11 / 0x15180;
      if (0xffffffff00000000 <= ((v11 - 0x7ff506c5) as u64) && (v7 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate25from_num_days_from_ce_opt(v11 as i32 + 0xaf93b), v7 != 0)) {
        v23 = (((v10 >> 0x3f) as u32 & 1000) + v10 as i32) * 1000000;
        v22 = ((v13 >> 0x3f) as u32 & 0x15180) + v13 as i32;
        v4 = v7;
      }
      else {
        __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&mut v4);
      }
      v8 = 0x107809501;
      v12 = 1;
      v9 = 6;
    }
  }
  else {
    if v7 != 0 { // branch-flip
      if v7 != 1 {
        v5 = CONCAT44(v5._4_4_,(*a1).field_0x4) as *mut u8;
        v11 = *((*a1).field_0x8 as *mut i64);
        v12 = 3;
        if (*a1).field_0x4 != 0 {
          v12 = 1;
        }
        v3._8_8_ = __RNvXs9_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3implNtB9_7Display3fmt as u64;
        v3._0_8_ = &mut v5 as u64;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x109362a56,v3);
        v10 = v11 % 1000;
        v11 = (v10 >> 0x3f) + v11 / 1000;
        v13 = v11 % 0x15180;
        v11 = (v13 >> 0x3f) + v11 / 0x15180;
        if (0xffffffff00000000 <= ((v11 - 0x7ff506c5) as u64) && (v7 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate25from_num_days_from_ce_opt(v11 as i32 + 0xaf93b), v7 != 0)) {
          v23 = (((v10 >> 0x3f) as u32 & 1000) + v10 as i32) * 1000000;
          v22 = ((v13 >> 0x3f) as u32 & 0x15180) + v13 as i32;
          v4 = v7;
        }
        else {
          __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&mut v4);
        }
        v8 = 0x107809501;
        v9 = 6;
        /* kuna: unstructured goto to label_100c62438 */ panic!("kuna: unstructured goto to label_100c62438");
      }
      v11 = *(*(&mut (*a1).field_0x8[8] as *mut [u8; 16]) as *mut i64);
      v8 = *(&mut (*a1).field_0x8[0x10] as *mut u64);
      v10 = *((*a1).field_0x8 as *mut i64);
      __RNvCs8hsSsqM5tuH_9delta_app26formatted_runner_log_entry(v3,v8,(*a1).field_0x20);
      if v3._0_8_ != 0 {
        /* kuna: unstructured goto to label_100c6213c */ panic!("kuna: unstructured goto to label_100c6213c");
      }
      v6._0_16_ = *(&mut (*a1).field_0x8[8] as *mut [u8; 16]);
      v20 = (*a1).field_0x20;
      v13 = v10 % 1000;
      v11 = (v13 >> 0x3f) + v10 / 1000;
      v10 = v11 % 0x15180;
      v11 = (v10 >> 0x3f) + v11 / 0x15180;
      if (0xffffffff00000000 <= ((v11 - 0x7ff506c5) as u64) && (v7 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate25from_num_days_from_ce_opt(v11 as i32 + 0xaf93b), v7 != 0)) {
        v23 = (((v13 >> 0x3f) as u32 & 1000) + v13 as i32) * 1000000;
        v22 = ((v10 >> 0x3f) as u32 & 0x15180) + v10 as i32;
        v4 = v7;
      }
      else {
        __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&mut v4);
      }
      v8 = 0x1078094f3;
      v12 = 2;
    }
    else {
      v11 = *(*(&mut (*a1).field_0x8[8] as *mut [u8; 16]) as *mut i64);
      v8 = *(&mut (*a1).field_0x8[0x10] as *mut u64);
      v10 = *((*a1).field_0x8 as *mut i64);
      __RNvCs8hsSsqM5tuH_9delta_app26formatted_runner_log_entry(v3,v8,(*a1).field_0x20);
      if v3._0_8_ != 0 {
// label_100c6213c:
        *(a0[2] as *mut u64) = v15;
        *(&mut a0[2][8] as *mut u64) = v16;
        *(a0[3] as *mut u64) = v17;
        *(&mut a0[3][8] as *mut u64) = v18;
        *(a0[4] as *mut u64) = v19;
        *a0 = v3._0_16_;
        a0[1] = v14._0_16_;
        if v11 == 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v11,1); // tail-call
        return;
      }
      v6._0_16_ = *(&mut (*a1).field_0x8[8] as *mut [u8; 16]);
      v20 = (*a1).field_0x20;
      v13 = v10 % 1000;
      v11 = (v13 >> 0x3f) + v10 / 1000;
      v10 = v11 % 0x15180;
      v11 = (v10 >> 0x3f) + v11 / 0x15180;
      if (0xffffffff00000000 <= ((v11 - 0x7ff506c5) as u64) && (v7 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate25from_num_days_from_ce_opt(v11 as i32 + 0xaf93b), v7 != 0)) {
        v23 = (((v13 >> 0x3f) as u32 & 1000) + v13 as i32) * 1000000;
        v22 = ((v10 >> 0x3f) as u32 & 0x15180) + v10 as i32;
        v4 = v7;
      }
      else {
        __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&mut v4);
      }
      v8 = 0x1078094e5;
      v12 = 3;
    }
    v9 = 0xe;
  }
// label_100c62438:
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(*a0 as i64 + 8,v8,v9);
  v8 = v6._0_8_;
  v9 = v6._8_8_ as u64;
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut a0[2],v6._8_8_,v20);
  if v8 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v8,1);
  }
  *(*a0 as *mut u64) = v12;
  *(&mut a0[3][8] as *mut u64) = CONCAT44(v22,v4);
  *(a0[4] as *mut i32) = v23;
  return;
}
