// Entry: 143d96d80
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_143d96d80(longlong param_1)

{
  longlong lVar1;
  longlong lVar2;
  char cVar3;
  int iVar4;
  
  FUN_1435937d0();
  lVar1 = *(longlong *)(param_1 + 0x2f8);
  if ((lVar1 != 0) && (lVar2 = *(longlong *)(lVar1 + 0xc0), lVar2 != 0)) {
    iVar4 = 0;
    if (0 < *(int *)(lVar2 + 0x40)) {
      do {
        if (*(longlong *)(*(longlong *)(lVar2 + 0x38) + (longlong)iVar4 * 0x18) == _DAT_1462f8330) {
          cVar3 = (char)iVar4 + *(char *)(lVar2 + 0x4c);
          goto LAB_143d96df2;
        }
        iVar4 = iVar4 + 1;
      } while (iVar4 < *(int *)(lVar2 + 0x40));
    }
    if (*(longlong *)(lVar2 + 0x30) != 0) {
      cVar3 = FUN_143d8cb50(*(longlong *)(lVar2 + 0x30),&DAT_1462f8330,0);
LAB_143d96df2:
      if (cVar3 != -1) {
        FUN_143d7b470(lVar1,cVar3,*(undefined8 *)(param_1 + 0x250));
      }
    }
  }
  return;
}


