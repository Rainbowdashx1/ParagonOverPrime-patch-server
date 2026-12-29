// Entry: 143d950e0
// Status: ok

void thunk_FUN_143d950f0(longlong param_1)

{
  int iVar1;
  longlong *plVar2;
  longlong lVar3;
  longlong lVar4;
  longlong *plVar5;
  byte bVar6;
  
  if ((*(byte *)(param_1 + 0x273) & 0x20) == 0) {
    if (*(longlong *)(param_1 + 0x1c0) != 0) {
      *(byte *)(param_1 + 0x1cc) = *(byte *)(param_1 + 0x1cc) | 1;
      FUN_143d97b60();
      if ((*(byte *)(param_1 + 0x273) & 4) == 0) {
        FUN_143d93ae0(param_1);
        bVar6 = 0;
        if (*(int *)(param_1 + 0x1c8) == 1) {
          bVar6 = 2;
        }
        lVar3 = *(longlong *)(param_1 + 0xa8);
        *(byte *)(param_1 + 0x273) = bVar6 | *(byte *)(param_1 + 0x273) & 0xfd | 0x20;
        if (((lVar3 != 0) || (lVar3 = FUN_1434d1aa0(param_1), lVar3 != 0)) &&
           (lVar3 = *(longlong *)(lVar3 + 0x128), lVar3 != 0)) {
          lVar4 = FUN_143e04f40();
          if (((*(int *)(lVar4 + 0x38) <= *(int *)(*(longlong *)(lVar3 + 0x10) + 0x38)) &&
              (*(longlong *)
                (*(longlong *)(*(longlong *)(lVar3 + 0x10) + 0x30) +
                (longlong)*(int *)(lVar4 + 0x38) * 8) == lVar4 + 0x30)) &&
             (lVar3 = *(longlong *)(lVar3 + 0xa0), lVar3 != 0)) {
            plVar2 = *(longlong **)(lVar3 + 0x40);
            iVar1 = *(int *)(lVar3 + 0x48);
            for (plVar5 = plVar2; plVar5 != plVar2 + iVar1; plVar5 = plVar5 + 1) {
              if (*plVar5 == param_1) {
                if ((int)((longlong)plVar5 - (longlong)plVar2 >> 3) != -1) goto LAB_143d921f9;
                break;
              }
            }
            *(int *)(lVar3 + 0x48) = iVar1 + 1;
            if (*(int *)(lVar3 + 0x4c) < iVar1 + 1) {
              FUN_1408133f0(lVar3 + 0x40);
            }
            *(longlong *)(*(longlong *)(lVar3 + 0x40) + (longlong)iVar1 * 8) = param_1;
          }
        }
LAB_143d921f9:
        FUN_143d92470(param_1,*(undefined8 *)(param_1 + 0x1c0));
        *(byte *)(param_1 + 0x1cc) = *(byte *)(param_1 + 0x1cc) & 0xfe;
      }
      return;
    }
  }
  else {
    if ((*(byte *)(param_1 + 0x273) & 0x10) != 0) {
      *(byte *)(param_1 + 0x1cc) = *(byte *)(param_1 + 0x1cc) | 1;
      return;
    }
    if (*(int *)(param_1 + 0x110) != 0) {
      FUN_143d94000(param_1,**(undefined8 **)(param_1 + 0x108),0,**(undefined8 **)(param_1 + 0x108),
                    0xffffffff,2,1);
    }
  }
  return;
}


