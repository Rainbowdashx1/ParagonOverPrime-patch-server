// Function: FUN_14153c120
// Entry: 14153c120
// Status: ok

undefined8 * FUN_14153c120(undefined8 *param_1,longlong *param_2,undefined8 param_3)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 uVar4;
  longlong lVar5;
  longlong lVar6;
  undefined8 *puStack_18;
  longlong *plStack_10;
  
  lVar5 = (**(code **)(*param_2 + 0x160))(param_2);
  lVar5 = *(longlong *)(lVar5 + 0x180);
  if (lVar5 != 0) {
    lVar6 = FUN_141b559b0();
    if (((*(int *)(lVar6 + 0x38) <= *(int *)(*(longlong *)(lVar5 + 0x10) + 0x38)) &&
        (*(longlong *)
          (*(longlong *)(*(longlong *)(lVar5 + 0x10) + 0x30) + (longlong)*(int *)(lVar6 + 0x38) * 8)
         == lVar6 + 0x30)) && (*(longlong *)(lVar5 + 0x2f0) != 0)) {
      FUN_1415329b0(*(longlong *)(lVar5 + 0x2f0),&puStack_18,param_3);
      if (puStack_18 != (undefined8 *)0x0) {
        *param_1 = 0;
        iVar3 = *(int *)(puStack_18 + 1);
        uVar4 = *puStack_18;
        *(int *)(param_1 + 1) = iVar3;
        if (iVar3 == 0) {
          *(undefined4 *)((longlong)param_1 + 0xc) = 0;
        }
        else {
          FUN_140863300(param_1,iVar3,0);
          func_0x0001443f7454(*param_1,uVar4,(longlong)iVar3 << 3);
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
  param_1[1] = 0;
  return param_1;
}


