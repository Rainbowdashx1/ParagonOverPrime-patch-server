
void FUN_1417aa070(longlong *param_1,longlong param_2,undefined1 param_3,char param_4)

{
  int *piVar1;
  int iVar2;
  char cVar3;
  uint uVar4;
  longlong lVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined8 uVar8;
  uint uVar9;
  undefined1 auStack_30 [16];
  undefined1 auStack_20 [8];
  longlong *plStack_18;
  
  if (param_2 != 0) {
    if (param_4 == '\0') {
      if (*(char *)((longlong)param_1 + 0x5dc) != '\0') {
        return;
      }
      lVar5 = (**(code **)(*param_1 + 0x160))();
      lVar5 = *(longlong *)(lVar5 + 0x120);
      if (lVar5 != 0) {
        lVar6 = FUN_141ad0c00();
        if ((*(int *)(lVar6 + 0x38) <= *(int *)(*(longlong *)(lVar5 + 0x10) + 0x38)) &&
           (*(longlong *)
             (*(longlong *)(*(longlong *)(lVar5 + 0x10) + 0x30) +
             (longlong)*(int *)(lVar6 + 0x38) * 8) == lVar6 + 0x30)) {
          iVar2 = *(int *)(lVar5 + 0xc);
          if (iVar2 < iRam00000001461958d4) {
            uVar9 = iVar2 >> 0x1f & 0xffff;
            uVar4 = iVar2 + uVar9;
            lVar6 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
                    (longlong)(int)((uVar4 & 0xffff) - uVar9) * 0x18;
          }
          else {
            lVar6 = 0;
          }
          if (((*(uint *)(lVar6 + 8) >> 0x1d & 1) == 0) &&
             (cVar3 = FUN_141769530(lVar5,param_1,param_2), cVar3 != '\0')) {
            return;
          }
        }
      }
    }
    FUN_141af1d10(param_1,param_2,param_3);
    if ((param_4 != '\0') &&
       (plVar7 = (longlong *)FUN_14144ace0(param_1,0x10), plVar7 != (longlong *)0x0)) {
      FUN_14145c750(plVar7,1,param_2);
      FUN_14145c650(plVar7,2,*(undefined1 *)((longlong)param_1 + 0x5ed));
      uVar8 = (**(code **)(*param_1 + 0x690))(param_1,auStack_30);
      FUN_14145c850(plVar7,3,uVar8);
      (**(code **)(*plVar7 + 0x18))(plVar7);
    }
    cVar3 = FUN_141a65c80(param_1,8);
    if (((cVar3 == '\0') && (cVar3 = FUN_141a65c80(param_1,9), cVar3 == '\0')) &&
       (cVar3 = FUN_141a65c80(param_1,6), cVar3 == '\0')) {
      if (*(char *)((longlong)param_1 + 0x5dc) == '\0') {
        uVar8 = 0;
      }
      else {
        uVar8 = *(undefined8 *)((longlong)param_1 + 0x5cc);
      }
      uVar8 = FUN_141a581c0(auStack_20,param_1,uVar8);
      FUN_141af1ab0(param_1,uVar8);
      if (plStack_18 != (longlong *)0x0) {
        LOCK();
        plVar7 = plStack_18 + 1;
        lVar5 = *plVar7;
        *(int *)plVar7 = (int)*plVar7 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plStack_18)(plStack_18);
          LOCK();
          piVar1 = (int *)((longlong)plStack_18 + 0xc);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 == 1) {
            (**(code **)(*plStack_18 + 8))(plStack_18,1);
          }
        }
      }
    }
    FUN_1416cf460(param_1);
    uVar8 = (**(code **)(*param_1 + 0x160))(param_1);
    lVar5 = FUN_141445570(uVar8);
    if (lVar5 != 0) {
      FUN_141452470(lVar5,param_1,1);
    }
  }
  return;
}

