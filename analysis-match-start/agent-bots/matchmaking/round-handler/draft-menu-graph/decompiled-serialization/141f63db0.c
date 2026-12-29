// Entry: 141f63db0
// Requested addresses: 141f63db0
// Status: ok

int * FUN_141f63db0(int *param_1,longlong param_2,longlong *param_3)

{
  int iVar1;
  int *piVar2;
  undefined8 uVar3;
  
  param_1[2] = -1;
  param_1[3] = -1;
  param_1[0] = 0;
  param_1[1] = 0;
  if ((*(byte *)(param_3 + 5) & 1) != 0) {
    piVar2 = *(int **)param_3[1];
    if ((int *)((undefined8 *)param_3[1])[1] < piVar2 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,param_1,4);
      }
      else {
        FUN_141d78c90(param_3,param_1);
      }
    }
    else {
      *param_1 = *piVar2;
      *(longlong *)param_3[1] = *(longlong *)param_3[1] + 4;
    }
    piVar2 = *(int **)param_3[1];
    if ((int *)((undefined8 *)param_3[1])[1] < piVar2 + 1) {
      if ((*(byte *)((longlong)param_3 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_3 + 0x150))(param_3,param_1 + 1,4);
      }
      else {
        FUN_141d78c90(param_3,param_1 + 1);
      }
    }
    else {
      param_1[1] = *piVar2;
      *(longlong *)param_3[1] = *(longlong *)param_3[1] + 4;
    }
    if (0 < param_1[1]) {
      uVar3 = (**(code **)(*param_3 + 0x28))(param_3);
      *(undefined8 *)(param_1 + 2) = uVar3;
    }
    iVar1 = *param_1;
    *(undefined4 *)(param_2 + 0x68) = 0;
    if (*(int *)(param_2 + 0x6c) != iVar1) {
      FUN_1408a34c0();
    }
    *(undefined4 *)(param_2 + 0x98) = 0;
    if (*(int *)(param_2 + 0x9c) != 0) {
      FUN_140864850(param_2 + 0x90,0);
    }
  }
  return param_1;
}


