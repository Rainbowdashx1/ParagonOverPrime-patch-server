// Entry: 141e18770
// Requested addresses: 141e18770
// Status: ok

void FUN_141e18770(longlong param_1,longlong *param_2)

{
  undefined4 *puVar1;
  longlong *plVar2;
  undefined1 *puVar3;
  undefined2 *puVar4;
  undefined2 auStackX_8 [4];
  
  FUN_141e18b60();
  *(byte *)((longlong)param_2 + 0x29) = *(byte *)((longlong)param_2 + 0x29) | 4;
  puVar1 = *(undefined4 **)param_2[1];
  if ((undefined4 *)((undefined8 *)param_2[1])[1] < puVar1 + 1) {
    if ((*(byte *)((longlong)param_2 + 0x29) & 0x20) == 0) {
      (**(code **)(*param_2 + 0x150))(param_2,param_1 + 0xb0,4);
    }
    else {
      FUN_141d78c90(param_2,param_1 + 0xb0);
    }
  }
  else {
    *(undefined4 *)(param_1 + 0xb0) = *puVar1;
    *(longlong *)param_2[1] = *(longlong *)param_2[1] + 4;
  }
  if ((*(byte *)(param_1 + 0xb0) & 0x40) != 0) {
    plVar2 = (longlong *)param_2[1];
    auStackX_8[0] = 0;
    if ((undefined2 *)plVar2[1] < (undefined2 *)*plVar2 + 1) {
      if ((*(byte *)((longlong)param_2 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_2 + 0x150))(param_2,auStackX_8,2);
      }
      else {
        FUN_141d78c20(param_2,auStackX_8);
      }
    }
    else {
      auStackX_8[0] = *(undefined2 *)*plVar2;
      *plVar2 = *plVar2 + 2;
    }
  }
  if (0x1c2 < (int)param_2[8]) {
    (**(code **)(*param_2 + 0x130))(param_2,param_1 + 200);
    puVar1 = *(undefined4 **)param_2[1];
    if ((undefined4 *)((undefined8 *)param_2[1])[1] < puVar1 + 1) {
      if ((*(byte *)((longlong)param_2 + 0x29) & 0x20) == 0) {
        (**(code **)(*param_2 + 0x150))(param_2,(undefined4 *)(param_1 + 0xd0),4);
      }
      else {
        FUN_141d78c90(param_2);
      }
    }
    else {
      *(undefined4 *)(param_1 + 0xd0) = *puVar1;
      *(longlong *)param_2[1] = *(longlong *)param_2[1] + 4;
    }
  }
  if ((*(uint *)(param_2 + 6) & 0x1000) == 0) {
    if ((*(byte *)(param_2 + 5) & 1) != 0) {
      func_0x000141e12710(param_1);
    }
    return;
  }
  puVar3 = *(undefined1 **)param_2[1];
  if ((undefined1 *)((undefined8 *)param_2[1])[1] < puVar3 + 1) {
    (**(code **)(*param_2 + 0x150))(param_2,param_1 + 0xb4,1);
  }
  else {
    *(undefined1 *)(param_1 + 0xb4) = *puVar3;
    *(longlong *)param_2[1] = *(longlong *)param_2[1] + 1;
  }
  puVar4 = *(undefined2 **)param_2[1];
  if ((undefined2 *)((undefined8 *)param_2[1])[1] < puVar4 + 1) {
    if ((*(byte *)((longlong)param_2 + 0x29) & 0x20) == 0) {
      (**(code **)(*param_2 + 0x150))(param_2,(undefined2 *)(param_1 + 0xb6),2);
    }
    else {
      FUN_141d78c20(param_2);
    }
  }
  else {
    *(undefined2 *)(param_1 + 0xb6) = *puVar4;
    *(longlong *)param_2[1] = *(longlong *)param_2[1] + 2;
  }
  puVar4 = *(undefined2 **)param_2[1];
  if ((undefined2 *)((undefined8 *)param_2[1])[1] < puVar4 + 1) {
    if ((*(byte *)((longlong)param_2 + 0x29) & 0x20) == 0) {
      (**(code **)(*param_2 + 0x150))(param_2,(undefined2 *)(param_1 + 0xb8),2);
    }
    else {
      FUN_141d78c20(param_2);
    }
  }
  else {
    *(undefined2 *)(param_1 + 0xb8) = *puVar4;
    *(longlong *)param_2[1] = *(longlong *)param_2[1] + 2;
  }
                    /* WARNING: Could not recover jumptable at 0x000141e18981. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*param_2 + 0x128))(param_2,param_1 + 0xc0);
  return;
}


