// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::cloud_runner_session::cloud_runner_connection_error_report
// Address: 0x103a0763c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common20cloud_runner_session36cloud_runner_connection_error_report(unsigned long a0,long *a1,unsigned long a2,unsigned long a3)
{
  char v1 [16]; // q0 | ram 0x10829b5d0 | stack - 0xb0
  long *v2; // stack - 0xd8 | x0
  long **v3; // stack - 0xd0 | x9
  unsigned long v4 [2]; // stack - 0xc0
  char v5; // stack - 0x31
  long v6; // x0
  void *v7; // stack - 0xc8
  unsigned long v8; // d0 | ram 0x10780c330 | stack - 0xa0
  unsigned long v9; // q0 | ram 0x10780c338 | stack - 0x98
  char *v10; // stack - 0x90
  unsigned long v11; // d0 | ram 0x107801800 | stack - 0x88
  unsigned long v12; // q0 | ram 0x107801808 | stack - 0x80
  char *v13; // stack - 0x78
  unsigned long v14; // stack - 0x70
  unsigned long v15; // d0 | ram 0x107d96e10 | stack - 0x68
  unsigned long v16; // stack - 0x60
  long ***v17; // stack - 0x58 | x10
  unsigned long *v18; // stack - 0x50 | x8
  unsigned long v19; // stack - 0x48
  
  memcpy(&v1,&dat_10829b5d0,0x10);
  v2 = a1;
  v6 = (**(void **)(*a1 + 0x20))(a1,v1);
  if (v6) { // branch-flip
    __RNvXsO_CshvfOvuTnwyl_21delta_remote_protocolNtB5_23CloudRunnerStartupErrorNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v1,v6);
    __RNvNtCs5yj3heXl1W2_12delta_common20cloud_runner_session33cloud_runner_startup_error_report(a0,v1);
  }
  else {
    if (dat_109a3e0f8) {
      v3 = &v2;
      v7 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v4[0] = 0;
      v13 = "delta_common::cloud_runner_sessioncloud Runner message was not binaryfailed to decode cloud Runner message";
      v14 = 0x22;
      v17 = &v3;
      v16 = 0x10829961f;
      *(unsigned __int128 *)v1 = ZEXT816(0x10829883d) << 0x40;
      v8 = dat_10780c330;
      v9 = dat_10780c338;
      v10 = "crates/delta_common/src/cloud_runner_session.rs";
      v11 = dat_107801800;
      v12 = dat_107801808;
      v15 = dat_107d96e10;
      v18 = v4;
      v19 = 0x109766d00;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&v5,v1);
    }
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReEB3_(a0,a2,a3,0x10975a9b0);
  }
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v2);
  return;
}
