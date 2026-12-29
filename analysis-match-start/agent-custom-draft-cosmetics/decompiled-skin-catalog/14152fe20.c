// Function: FUN_14152fe20
// Entry: 14152fe20
// Status: ok

undefined8 * FUN_14152fe20(undefined8 *param_1,longlong *param_2,undefined8 param_3)

{
  longlong *plVar1;
  int *piVar2;
  longlong lVar3;
  longlong lVar4;
  undefined8 *puStack_18;
  longlong *plStack_10;
  
  lVar3 = (**(code **)(*param_2 + 0x160))(param_2);
  lVar3 = *(longlong *)(lVar3 + 0x180);
  if (lVar3 != 0) {
    lVar4 = FUN_141b559b0();
    if (((*(int *)(lVar4 + 0x38) <= *(int *)(*(longlong *)(lVar3 + 0x10) + 0x38)) &&
        (*(longlong *)
          (*(longlong *)(*(longlong *)(lVar3 + 0x10) + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8)
         == lVar4 + 0x30)) && (*(longlong *)(lVar3 + 0x2f0) != 0)) {
      FUN_1415329b0(*(longlong *)(lVar3 + 0x2f0),&puStack_18,param_3);
      if ((puStack_18 != (undefined8 *)0x0) && (0 < *(int *)(puStack_18 + 1))) {
        *param_1 = *(undefined8 *)*puStack_18;
        if (plStack_10 != (longlong *)0x0) {
          plVar1 = plStack_10 + 1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          if ((int)*plVar1 == 0) {
            (**(code **)*plStack_10)(plStack_10);
            piVar2 = (int *)((longlong)plStack_10 + 0xc);
            *piVar2 = *piVar2 + -1;
            if (*piVar2 == 0) {
              (**(code **)(*plStack_10 + 8))(plStack_10,1);
            }
          }
        }
        return param_1;
      }
      if (plStack_10 != (longlong *)0x0) {
        plVar1 = plStack_10 + 1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        if ((int)*plVar1 == 0) {
          (**(code **)*plStack_10)(plStack_10);
          piVar2 = (int *)((longlong)plStack_10 + 0xc);
          *piVar2 = *piVar2 + -1;
          if (*piVar2 == 0) {
            (**(code **)(*plStack_10 + 8))(plStack_10,1);
          }
        }
      }
    }
  }
  *param_1 = 0;
  return param_1;
}


