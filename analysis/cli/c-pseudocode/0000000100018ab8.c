// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x100018ab8

void __RNvCs40CL2fjZNU_5delta21normalize_open_target(long *a0,long *a1)
{
  unsigned long v1; // x23
  long v2; // stack - 0xa8 | x20 | x24
  long v3; // stack - 0xa0 | x0 | x21 | x23
  long v4; // stack - 0x90 | x8 | x9
  long v5; // stack - 0xa8 | x24
  long v6; // stack - 0x60 | x21
  long *v7; // stack - 0x50 | x8
  long v8; // stack - 0xa8 | x20 | x24 | x8
  long v9; // stack - 0x60 | stack - 0xa0 | x0 | x21 | x23
  long v10; // stack - 0x58 | stack - 0x98 | x22
  unsigned __int128 v11; // x1:x0
  long v12; // stack - 0xa0 | x23
  long v13; // stack - 0x58 | stack - 0x98 | x22
  char v14; // stack - 0x88 | w8
  undefined7 v15; // stack - 0x87
  unsigned long v16; // stack - 0x80 | x24
  long v17; // stack - 0x58 | x22
  void *v18; // stack - 0x48
  
  v8 = *a1;
  if (v8 == -1) {
    v8 = -1;
    goto label_100018bd4;
  }
  v9 = a1[1];
  v10 = a1[2];
  __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&v4,v9,v10);
  if (v4 != 1) {
    v1 = CONCAT71(v15,v14);
    __RNvNtCsf6Ugp14WWaS_9delta_app3url14parse_join_url(&v4,v1,v16);
    if ((v4 || CONCAT71(v15,v14)) || (__RNvNtCs5yj3heXl1W2_12delta_common10thread_url16parse_thread_url(&v4,v1,v16), v14 != '\x02')) goto label_100018bac;
    v11 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs40CL2fjZNU_5delta(v1,v16);
    if (__RNvCslNj21SK8CUd_21delta_release_channel22strip_delta_url_prefix(SUB168(v11,0),SUB168(v11,8),1,0)) goto label_100018bac;
  }
  if (v10) { // branch-flip
    __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(&v5,v9,v10);
    v2 = v5;
    v3 = v12;
    if (v5 == -1) goto label_100018bf8;
  }
  else {
    v12 = 0x1007602d8;
label_100018bf8:
    v7 = &v6;
    v18 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v6 = v9;
    v17 = v10;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x10072c889,&v7);
    v13 = v10;
    v2 = -1;
    v3 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v12,&v4);
  }
  v10 = v13;
  if (v8)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v8,1);
  if (v2 != -1) {
    v8 = v2;
    v9 = v3;
label_100018bac:
    *a0 = v8;
    a0[1] = v9;
    a0[2] = v10;
    return;
  }
  v8 = -2;
  a0[1] = v3;
label_100018bd4:
  *a0 = v8;
  return;
}