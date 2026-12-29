// Entry: 14339d740
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

char FUN_14339d740(longlong *param_1)

{
  ulonglong uVar1;
  byte bVar2;
  char cVar3;
  longlong lVar4;
  longlong *plVar5;
  
  lVar4 = (**(code **)(*param_1 + 0x160))();
  uVar1 = param_1[0x1d];
  bVar2 = func_0x000141d81700(uVar1 & 0xffffffff,0x11a);
  if (((int)(uVar1 >> 0x20) == 0 & bVar2) == 0) {
    plVar5 = (longlong *)FUN_143a0d810(_DAT_1462cb020,lVar4,uVar1);
  }
  else {
    if (lVar4 == 0) {
      return '\0';
    }
    plVar5 = *(longlong **)(lVar4 + 0x38);
  }
  if ((plVar5 == (longlong *)0x0) &&
     ((lVar4 == 0 || (plVar5 = *(longlong **)(lVar4 + 0xe0), plVar5 == (longlong *)0x0)))) {
    return '\0';
  }
  cVar3 = (**(code **)(*plVar5 + 0x378))();
  if (cVar3 == '\0') {
    return '\x03';
  }
  return (DAT_146111964 != '\0') + '\x01';
}


