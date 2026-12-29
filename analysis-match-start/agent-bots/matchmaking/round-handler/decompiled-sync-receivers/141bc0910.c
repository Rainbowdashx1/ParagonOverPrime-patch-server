// Function: FUN_141bc0910
// Entry: 141bc0910
// Status: ok

void FUN_141bc0910(longlong *param_1,longlong param_2)

{
  longlong alStack_18 [2];
  
  alStack_18[0] = 0;
  alStack_18[1] = 0;
  FUN_141f58f70();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,alStack_18);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),alStack_18);
  }
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  (**(code **)(*param_1 + 0x448))(param_1,alStack_18);
  if (alStack_18[0] != 0) {
    FUN_141ca4720();
  }
  return;
}


