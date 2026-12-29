// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_model_providers::baseten::session_affinity_headers
// Address: 0x102dd55f0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers7baseten24session_affinity_headers(mut a0: *mut u8, mut a1: i64)
{
  let mut v1: u8; // w10
  let mut v2: [u8; 16]; // stack - 0xd0
  let mut v3: [u8; 16]; // q3 | stack - 0x80 | stack - 0xd0
  let mut v4: u8; // stack - 0x31
  let mut v5: [u8; 16]; // q1 | stack - 0x60
  let mut v6: *mut [u8; 16]; // stack - 0xc8 | x0 | x19
  let mut v7: i64; // ram 0x1099fcbc0 | tmp_ldxn | x1 | x20 | x8
  let mut v8: *mut u8; // x9
  let mut v9: *mut u8; // x0 | x21 | x9
  let mut v10: u64; // stack - 0xb8
  let mut v11: [u8; 16]; // q1 | stack - 0x60 | stack - 0xb0
  let mut v12: [u8; 16]; // q0 | stack - 0x50 | stack - 0xa0
  let mut v13: i64; // stack - 0x90 | x8
  let mut v14: [u8; 16]; // q2 | stack - 0x70 | stack - 0xc0
  let mut v15: [u8; 16]; // q0 | stack - 0x50
  let mut v16: u8; // stack - 0x40
  let mut v17: [u8; 7]; // stack - 0x3f
  let mut v19: [u8; 16]; // stack - 0xc0
  
  v7 = dat_1099fcbc0;
  if a0 != core::ptr::null_mut__ { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
    if v6 != core::ptr::null_mut__ {
      __RNvMs_NtNtCsfEQ4U5E6tFz_4http6header4nameNtB4_10HeaderName11from_static(v3,_x_session_affinitya_hexadecimal_session_affinity_is_a_valid_HTTP_header_valuegpt_6_1_solgpt_5_6_lunagpt_5_6_terragpt_5_5gpt_5_4gpt_5_4_miniDelta_couldn_t_prepare_this_request_for_OpenAI_unknowndelta_model_providers::open_aiapi_openai_com_,0x12);
      if a1 != 0 {
        v7 = a1;
        v9 = a0;
        loop {
          v8 = &mut v9[1];
          v1 = *v9;
          if 0x1f < v1 {
            if v1 != 0x7f {
              /* kuna: unstructured goto to label_102dd5654 */ panic!("kuna: unstructured goto to label_102dd5654");
            }
// label_102dd5670:
            __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_hexadecimal_session_affinity_is_a_valid_HTTP_header_valuegpt_6_1_solgpt_5_6_lunagpt_5_6_terragpt_5_5gpt_5_4gpt_5_4_miniDelta_couldn_t_prepare_this_request_for_OpenAI_unknowndelta_model_providers::open_aiapi_openai_com_,0x3b,&mut v4,0x109673f78,0x1096741d8);
            break;
          }
          if v1 != 9 {
            /* kuna: unstructured goto to label_102dd5670 */ panic!("kuna: unstructured goto to label_102dd5670");
          }
// label_102dd5654:
          v7 -= 1;
          v9 = v8;
          if !(v7 != 0) {
            break;
          }
        }
      }
      __RNvMNtCs4z3ic4TTpvl_5bytes5bytesNtB2_5Bytes15copy_from_slice(v5,a0,a1);
      v16 = 0;
      v11._0_16_ = v5._0_16_;
      v12._0_16_ = v15._0_16_;
      v13 = (v17 as u64) << 8;
      v6[2] = v5._0_16_;
      v6[3] = v15._0_16_;
      *(v6[4] as *mut i64) = v13;
      *v6 = v3._0_16_;
      v6[1] = v14._0_16_;
      v2 = CONCAT88(v6,1);
      v10 = SUB168(v14._0_16_,8);
      v19 = CONCAT88(v10,1);
      __RNvMs_Cscl3pExGUeai_11http_clientNtB4_13CustomHeaders3new(&mut v2);
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
  }
  else {
    dat_1099fcbc0 += 1;
    if 0 <= v7 {
      return;
    }
  }
  (*(SoftwareBreakpoint(1,0x102dd5730) as *mut *const ()))(); // jump-as-call
  return;
}
