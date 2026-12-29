// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x1000187c0

unsigned long __RNvCs40CL2fjZNU_5delta20finish_private_owner(void *a0)
{
  unsigned int v1; // stack - 0x40 | w8
  int v2; // w0
  long v3; // x0
  unsigned __int128 v4; // x1:x0
  char v5 [12]; // w1:x0
  char v6 [12]; // w1:x0
  int v7; // stack - 0x3c | w8
  unsigned long v8; // stack - 0x38
  
  v2 = ((int *)a0)[3];
  ((unsigned int *)a0)[3] = 0xffffffff;
  if (v2 != -1)
    v2 = close(v2);
  v4 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now(v2);
  v5 = __RNvXs_NtCs82bWklYMk3w_3std4timeNtB4_7InstantINtNtNtCs8Mbv00yxnRz_4core3ops5arith3AddNtNtBN_4time8DurationE3add(SUB168(v4,0),SUB168(v4,8),5,0,0x10075d440);
  while( true ) {
    __RNvMsT_NtCs82bWklYMk3w_3std7processNtB5_5Child8try_wait(&v1,a0);
    if (v1 & 1)
      return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v8); // tail-call
    if (v7)
      return 0;
    v6 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    if (SUB128(v6,0) != SUB128(v5,0)) { // branch-flip
      if (SUB128(v5,0) <= SUB128(v6,0)) goto label_100018858;
    }
    else if (SUB124(v5,8) <= SUB124(v6,8)) {
label_100018858:
      v3 = __RNvMsT_NtCs82bWklYMk3w_3std7processNtB5_5Child4kill(a0);
      if (v3)
        return __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs40CL2fjZNU_5delta(v3,0x10067b7ea,0x20); // tail-call
      __RNvMsT_NtCs82bWklYMk3w_3std7processNtB5_5Child4wait(&v1,a0);
      if (v1 != 1)
        return 0;
      return __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs40CL2fjZNU_5delta(v8,0x10067b80a,0x20); // tail-call
    }
    __RNvNtNtCs82bWklYMk3w_3std6thread9functions5sleep(0,25000000);
  }
}