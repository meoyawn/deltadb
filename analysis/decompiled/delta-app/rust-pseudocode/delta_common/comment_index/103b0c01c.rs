// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::comment_index::CommentIndex>::new_with_agent_comment_replies_inline
// Address: 0x103b0c01c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_NtCs5yj3heXl1W2_12delta_common13comment_indexNtB5_12CommentIndex37new_with_agent_comment_replies_inline(mut a0: *mut struct_52, mut a1: u8, mut a2: *mut u64)
{
  let mut v1: [u8; 16]; // q0 | q2 | ram 0x1097657a0 | stack - 0x80
  let mut v2: *mut [u8; 16]; // stack - 0x90 | x0 | x21 | x8
  let mut v3: *mut [u8; 16]; // x0 | x24
  let mut v4: *mut [u8; 16]; // x0 | x23
  let mut v5: *mut [u8; 16]; // x0 | x26
  let mut v6: *mut [u8; 16]; // x0 | x25
  let mut v7: *mut [u8; 16]; // x0 | x27
  let mut v8: *mut [u8; 16]; // x0 | x28
  let mut v9: *mut [u8; 16]; // x0 | x21
  let mut v10: *mut [u8; 16]; // x0 | x20
  let mut v11: *mut [u8; 16]; // x0 | x22
  let mut v12: *mut struct_16; // x0
  let mut v13: [u8; 16]; // d0 | q0 | q1 | ram 0x106fe71f0 | stack - 0x90
  let mut v14: [u8; 16]; // d0 | q0 | q1 | q2 | ram 0x109765790 | stack - 0x70
  let mut v15: [u8; 16]; // d0 | q0
  let mut v16: [u8; 16]; // d0 | q0
  let mut v17: [u8; 16]; // d0 | q0
  let mut v18: [u8; 16]; // d0 | q0
  let mut v19: u64; // q0
  let mut v20: [u8; 16]; // d1 | q1
  let mut v21: [u8; 16]; // d1 | q1
  let mut v22: [u8; 16]; // d1 | q1
  let mut v23: [u8; 16]; // d1 | q1
  let mut v24: u64; // d1
  let mut v25: u64; // q1
  let mut v26: u64; // d1 | stack - 0x80
  let mut v27: u64; // q1 | stack - 0x78
  let mut v28: u64; // d0 | stack - 0x70
  let mut v29: u64; // q0 | stack - 0x68
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x8c0,8) as *mut [u8; 16];
  if v2 != core::ptr::null_mut__ { // branch-flip
    v13._8_8_ = 1;
    v13._0_8_ = 1;
    *v2 = v13._0_16_;
    *(v2[1] as *mut u64) = 1;
    *(&mut v2[0x8b][8] as *mut u64) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe30,8) as *mut [u8; 16];
    v13._0_16_ = dat_106fe71f0;
    if v3 != core::ptr::null_mut__ {
      v14._8_8_ = 1;
      v14._0_8_ = 1;
      *v3 = v14._0_16_;
      v3[1] = dat_106fe71f0;
      *(v3[2] as *mut u32) = 0;
      *(&mut v3[0x32][8] as *mut u32) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
      v1 = dat_1097657a0;
      v14._0_16_ = dat_109765790;
      if v4 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103b0c32c */ panic!("kuna: unstructured goto to label_103b0c32c");
      }
      v15._8_8_ = 1;
      v15._0_8_ = 1;
      *v4 = v15._0_16_;
      v4[1] = v14._0_16_;
      v4[2] = v1;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x530,8) as *mut [u8; 16];
      if v5 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x530); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v20._8_8_ = 1;
      v20._0_8_ = 1;
      *v5 = v20._0_16_;
      v5[1] = v13._0_16_;
      *(v5[2] as *mut u32) = 0;
      *(&mut v5[0x32][8] as *mut u32) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
      if v6 != core::ptr::null_mut__ { // branch-flip
        v21._8_8_ = 1;
        v21._0_8_ = 1;
        *v6 = v21._0_16_;
        v6[1] = v14._0_16_;
        v6[2] = v1;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
        if v7 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103b0c32c */ panic!("kuna: unstructured goto to label_103b0c32c");
        }
        v22._8_8_ = 1;
        v22._0_8_ = 1;
        *v7 = v22._0_16_;
        v7[1] = v14._0_16_;
        v7[2] = v1;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
        if v8 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103b0c32c */ panic!("kuna: unstructured goto to label_103b0c32c");
        }
        v23._8_8_ = 1;
        v23._0_8_ = 1;
        *v8 = v23._0_16_;
        v8[1] = v14._0_16_;
        v8[2] = v1;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
        if v9 != core::ptr::null_mut__ {
          v16._8_8_ = 1;
          v16._0_8_ = 1;
          *v9 = v16._0_16_;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
          if v10 != core::ptr::null_mut__ {
            v17._8_8_ = 1;
            v17._0_8_ = 1;
            *v10 = v17._0_16_;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
            if v11 != core::ptr::null_mut__ {
              v18._8_8_ = 1;
              v18._0_8_ = 1;
              *v11 = v18._0_16_;
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut struct_16;
              if v12 != core::ptr::null_mut__ {
                (*v12).field_0x0 = 1;
                (*v12).field_0x8 = 1;
                (*a0).field_0xbd0 = v3;
                (*a0).field_0xbd8 = 0;
                (*a0).field_0xbf0 = 0;
                (*a0).field_0xc00 = v5;
                (*a0).field_0xc08 = 0;
                (*a0).field_0xc20 = 0;
                (*a0).field_0xd08 = 0;
                (*a0).field_0xcf8 = 0;
                (*a0).field_0xd00 = 0;
                (*a0).field_0x0 = 0;
                (*a0).field_0x8 = 0;
                (*a0).field_0x10 = 2;
                (*a0).field_0xa0 = 2;
                (*a0).field_0x130 = 0xffffffffffffffff;
                (*a0).field_0x1c0 = 0;
                (*a0).field_0x1c8 = 8;
                (*a0).field_0x1d0 = dat_106fe71c0;
                (*a0).field_0x1d8 = dat_106fe71c8;
                (*a0).field_0x850 = 2;
                (*a0).field_0x860 = 0xff;
                (*a0).field_0x9f8 = 0xff;
                (*a0).field_0xba8 = v2;
                v26 = SUB168(v1,0);
                v27 = SUB168(v1,8);
                v28 = SUB168(v14._0_16_,0);
                v29 = SUB168(v14._0_16_,8);
                (*a0).field_0xbb0 = v28;
                (*a0).field_0xbb8 = v29;
                (*a0).field_0xbc0 = v26;
                (*a0).field_0xbc8 = v27;
                (*a0).field_0xbf8 = v4;
                (*a0).field_0xc28 = v28;
                (*a0).field_0xc30 = v29;
                (*a0).field_0xc38 = v26;
                (*a0).field_0xc40 = v27;
                (*a0).field_0xc48 = v28;
                (*a0).field_0xc50 = v29;
                (*a0).field_0xc58 = v26;
                (*a0).field_0xc60 = v27;
                (*a0).field_0xc68 = v28;
                (*a0).field_0xc70 = v29;
                (*a0).field_0xc78 = v26;
                (*a0).field_0xc80 = v27;
                (*a0).field_0xc88 = v28;
                (*a0).field_0xc90 = v29;
                (*a0).field_0xc98 = v26;
                (*a0).field_0xca0 = v27;
                (*a0).field_0xca8 = v6;
                (*a0).field_0xcb0 = v7;
                (*a0).field_0xcb8 = v8;
                (*a0).field_0xcc0 = v9;
                (*a0).field_0xcc8 = 0;
                (*a0).field_0xcd0 = v10;
                (*a0).field_0xcd8 = 0;
                (*a0).field_0xce0 = v11;
                (*a0).field_0xce8 = 0;
                (*a0).field_0xcf0 = v12 as *mut u64;
                (*a0).field_0xd30 = a1;
                v24 = *a2;
                v25 = a2[1];
                v19 = a2[3];
                (*a0).field_0xd20 = a2[2];
                (*a0).field_0xd28 = v19;
                (*a0).field_0xd10 = v24;
                (*a0).field_0xd18 = v25;
                return;
              }
            }
          }
        }
      }
      else {
// label_103b0c32c:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x8c0); // crossjump-dupe
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x8c0);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xe30);
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x530);
}
