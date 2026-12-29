// Entry: 1419b37f0
// Requested addresses: 1419b37f0
// Status: ok

void FUN_1419b37f0(longlong param_1,int param_2)

{
  undefined8 uVar1;
  longlong lVar2;
  
  FUN_141bae1e0();
  if ((*(int *)(param_1 + 0x2b0) != param_2) || (*(char *)(param_1 + 0x2a9) != '\0')) {
    *(undefined4 *)(param_1 + 0x2ac) = 1;
    uVar1 = func_0x00014153d070(param_1);
    FUN_141553440(uVar1);
    uVar1 = func_0x000141445560(param_1);
    FUN_1414519d0(uVar1);
    *(int *)(param_1 + 0x2b0) = param_2;
    lVar2 = FUN_1414e04a0(param_1);
    *(undefined4 *)(lVar2 + 0x498) = *(undefined4 *)(param_1 + 0x2b0);
    uVar1 = FUN_1414e04a0(param_1);
    FUN_1414fcc80(uVar1,*(undefined4 *)(param_1 + 0x2b0),*(undefined4 *)(param_1 + 0x2ac),10);
  }
  return;
}


