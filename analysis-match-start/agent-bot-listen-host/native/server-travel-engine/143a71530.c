// Entry: 143a71530
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined1 FUN_143a71530(longlong param_1,undefined8 param_2,byte param_3,char param_4)

{
  longlong *plVar1;
  char cVar2;
  longlong lVar3;
  
  plVar1 = *(longlong **)(param_1 + 0x118);
  if ((plVar1 != (longlong *)0x0) && (cVar2 = (**(code **)(*plVar1 + 0x708))(plVar1), cVar2 == '\0')
     ) {
    return 0;
  }
  *(byte *)(param_1 + 0x5e9) = (param_3 ^ 1) * '\x02';
  if ((*(int *)(param_1 + 0x5f8) < 2) &&
     ((lVar3 = FUN_143a1c7c0(_DAT_1462cb020,param_1), *(char *)(lVar3 + 0x90) == '\0' ||
      (param_4 != '\0')))) {
    FUN_140b8a880(param_1 + 0x5f0,param_2);
    if (plVar1 == (longlong *)0x0) {
      *(undefined4 *)(param_1 + 0x5dc) = 0;
    }
    else if (param_4 == '\0') {
      (**(code **)(*plVar1 + 0x710))(plVar1,param_2,param_3);
    }
  }
  return 1;
}


