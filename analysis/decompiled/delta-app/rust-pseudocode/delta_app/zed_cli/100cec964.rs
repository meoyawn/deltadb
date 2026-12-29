// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::zed_cli::launch_zed::<[&std::path::Path; 1], &std::path::Path>
// Address: 0x100cec964; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCs8hsSsqM5tuH_9delta_app7zed_cli10launch_zedARNtNtCs82bWklYMk3w_3std4path4Pathj1_BN_EB4_(mut a0: *mut struct_16) -> [u8; 16]
{
  let mut v1: i64; // stack - 0x120 | x19
  let mut v2: [i32; 2]; // stack - 0x58 | w8
  let mut v3: u64; // x0
  let mut v4: [u8; 16]; // stack - 0x50 | x1:x0 | x21
  let mut v5: u64; // stack - 0x118 | x20
  let mut v6: u64; // stack - 0x110 | x1
  let mut v7: u64; // stack - 0x50 | x1 | x21
  let mut v8: u64; // stack - 0x48 | x22
  
  __RNvNtCs8hsSsqM5tuH_9delta_app7zed_cli21locate_zed_executable(&mut v1);
  if v1 != -1 { // branch-flip
    __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3new(&mut v1,v5,v6);
    __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v1,(*a0).field_0x0,(*a0).field_0x8);
    __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command5spawn(v2,&mut v1);
    if v2[0] != 2 {
      if v7 >> 0x20 != 0xffffffff {
        close((v7 >> 0x20) as i32);
      }
      if v8 as i32 != -1 {
        close(v8 as i32);
      }
      if v8 >> 0x20 != 0xffffffff {
        close((v8 >> 0x20) as i32);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs8hsSsqM5tuH_9delta_app(&mut v1);
      if v1 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1,1);
      }
      v3 = 0;
      v4._8_8_ = v7; // return-dupe
      v4._0_8_ = v3;
      return v4._0_16_;
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs8hsSsqM5tuH_9delta_app(&mut v1);
    if v1 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1,1);
    }
  }
  else {
    v7 = 0;
  }
  v3 = 1;
  v4._8_8_ = v7;
  v4._0_8_ = v3;
  return v4._0_16_;
}
