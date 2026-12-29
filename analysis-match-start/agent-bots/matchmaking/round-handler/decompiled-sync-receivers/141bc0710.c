// Function: FUN_141bc0710
// Entry: 141bc0710
// Status: ok

void FUN_141bc0710(longlong *param_1,longlong param_2)

{
  undefined1 auStackX_8 [8];
  
  auStackX_8[0] = 0;
  FUN_141f14af0();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,auStackX_8);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),auStackX_8);
  }
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  (**(code **)(*param_1 + 0x420))(param_1,auStackX_8[0]);
  return;
}


