// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x100017e0c

void __RNvCs40CL2fjZNU_5delta17current_thread_id(long *a0)
{
  unsigned int v1 [2]; // stack - 0x40 | w8
  long v2; // d0 | stack - 0x38 | x1
  long v3; // q0 | stack - 0x30
  long v4; // stack - 0x28 | x8
  
  __RNvNvNtCs82bWklYMk3w_3std3env3var5inner(v1,"DELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0x17);
  if (!(v1[0] & 1)) {
    *a0 = v2;
    a0[1] = v3;
    a0[2] = v4;
    return;
  }
  *a0 = -1;
  if (v2 == -1 || !v2)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1); // tail-call
  return;
}