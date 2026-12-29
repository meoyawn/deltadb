// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x100017310

void __RNvCs40CL2fjZNU_5delta12wait_for_app(struct_1 *a0,unsigned long a1,unsigned long a2,unsigned long a3) // return-dupe x2
{
  void *v1; // stack - 0x78 | x25
  unsigned long v2; // stack - 0x80 | w8 | x9
  void *v3; // stack - 0x78 | stack - 0x88 | w8 | x25 | x8
  void *v4; // stack - 0x78 | stack - 0x88 | x25
  unsigned long v5; // x0
  unsigned long v6; // x0 | x26
  unsigned long v7; // x27
  unsigned __int128 v8; // x1:x0
  char v9 [12]; // w1:x0
  char v10 [12]; // w1:x0
  void **v11; // stack - 0x70 | x8
  void *v12; // stack - 0x68
  
  v8 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
  v9 = __RNvXs_NtCs82bWklYMk3w_3std4timeNtB4_7InstantINtNtNtCs8Mbv00yxnRz_4core3ops5arith3AddNtNtBN_4time8DurationE3add(SUB168(v8,0),SUB168(v8,8),0x1e,0,0x10075d3f8);
  __RINvMs_NtNtNtNtCs82bWklYMk3w_3std2os4unix3net6streamNtB5_10UnixStream7connectRNtNtBd_4path4PathECs40CL2fjZNU_5delta(&v2,a1,a2);
  if ((int)v2 == 1) {
    do {
      v1 = v3;
      v10 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
      if (SUB128(v10,0) != SUB128(v9,0)) { // branch-flip
        if (SUB128(v9,0) <= SUB128(v10,0)) goto label_1000174a0;
      }
      else if (SUB124(v9,8) <= SUB124(v10,8)) {
label_1000174a0:
        v4 = v1;
        v2 = &dat_10067e9f0;
        v3 = __RNvXsa_NtCs8Mbv00yxnRz_4core4timeNtB5_8DurationNtNtB7_3fmt5Debug3fmt;
        v11 = &v4;
        v12 = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
        a0->field_0x8 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10072be01,&v2);
        a0->field_0x0 = 1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtB4_2io5error5ErrorECs40CL2fjZNU_5delta(v4);
        return;
      }
      v7 = (unsigned long)v1 & 3;
      if (2 <= v7) { // branch-flip
        v6 = (unsigned long)v1 >> 0x20;
        if (v7 == 2)
          v6 = (**(void **)(__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8))(v6);
      }
      else if (v7) // branch-flip
        v6 = (unsigned char)v1[0x1f];
      else {
        v6 = (unsigned char)v1[0x10];
      }
      if (v6 & 0xfd) {
        v5 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v1);
label_1000174a0:
        a0->field_0x8 = v5;
        a0->field_0x0 = 1;
        return;
      }
      if ((2 <= v7 - 2) && (v7)) {
        v3 = &v1[-1];
        v2 = CONCAT71(SUB87(v2,1),3);
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v3);
      }
      __RNvMsT_NtCs82bWklYMk3w_3std7processNtB5_5Child8try_wait(&v2,a3);
      if ((int)v2 == 1) {
        v5 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs40CL2fjZNU_5delta(v3,"failed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0x21);
        goto label_1000174a0;
      }
      if (((int *)&v2)[1] == 1) {
        v4 = (void *)CONCAT44(((unsigned int *)&v4)[1],(int)v3);
        if ((int)v3) {
          v2 = &v4;
          v3 = __RNvXsI_NtCs82bWklYMk3w_3std7processNtB5_10ExitStatusNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v5 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10072bdd8,&v2);
          goto label_1000174a0;
        }
      }
      __RNvNtNtCs82bWklYMk3w_3std6thread9functions5sleep(0,50000000);
      __RINvMs_NtNtNtNtCs82bWklYMk3w_3std2os4unix3net6streamNtB5_10UnixStream7connectRNtNtBd_4path4PathECs40CL2fjZNU_5delta(&v2,a1,a2);
    } while (v2 & 1);
  }
  a0->field_0x0 = 0;
  a0->field_0x4 = ((unsigned int *)&v2)[1];
  return;
}