// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::zed_cli::launch_zed::<[&std::path::Path; 1], &std::path::Path>
// Address: 0x100cec964; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RINvNtCs8hsSsqM5tuH_9delta_app7zed_cli10launch_zedARNtNtCs82bWklYMk3w_3std4path4Pathj1_BN_EB4_(struct_16 *a0)
{
  long v1; // stack - 0x120 | x19
  int v2 [2]; // stack - 0x58 | w8
  unsigned long v3; // x0
  char v4 [16]; // stack - 0x50 | x1:x0 | x21
  unsigned long v5; // stack - 0x118 | x20
  unsigned long v6; // stack - 0x110 | x1
  unsigned long v7; // stack - 0x50 | x1 | x21
  unsigned long v8; // stack - 0x48 | x22
  
  __RNvNtCs8hsSsqM5tuH_9delta_app7zed_cli21locate_zed_executable(&v1);
  if (v1 != -1) { // branch-flip
    __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3new(&v1,v5,v6);
    __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&v1,a0->field_0x0,a0->field_0x8);
    __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command5spawn(v2,&v1);
    if (v2[0] != 2) {
      if (v7 >> 0x20 != 0xffffffff)
        close(v7 >> 0x20);
      if ((int)v8 != -1)
        close(v8);
      if (v8 >> 0x20 != 0xffffffff)
        close(v8 >> 0x20);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs8hsSsqM5tuH_9delta_app(&v1);
      if (v1)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1,1);
      v3 = 0;
      *(unsigned long *)&v4[8] = v7; // return-dupe
      *(unsigned long *)v4 = v3;
      return *(unsigned __int128 *)v4;
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs8hsSsqM5tuH_9delta_app(&v1);
    if (v1)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1,1);
  }
  else {
    v7 = 0;
  }
  v3 = 1;
  *(unsigned long *)&v4[8] = v7;
  *(unsigned long *)v4 = v3;
  return *(unsigned __int128 *)v4;
}
