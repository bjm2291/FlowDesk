function buildSeed(){
  var yesterday = shift(TODAY_STR, -1);
  var tomorrow = shift(TODAY_STR, 1);
  var upcoming = shift(TODAY_STR, 4);
  return {
    version: 1,
    projects: [
      {id:'p1',name:'示例项目',desc:'筹备一场虚构的社区读书活动',color:'indigo'},
      {id:'p2',name:'日常安排',desc:'管理日常待办和时间安排',color:'emerald'},
      {id:'p3',name:'阅读计划',desc:'记录阅读进度与读书笔记',color:'amber'}
    ],
    tasks: [
      {id:'t1',title:'准备读书活动提纲',desc:'确定三个讨论主题',projectId:'p1',priority:'q1',status:'in_progress',due:TODAY_STR,pomosEst:2,pomosDone:1,isToday:true,isTop3:true,subtasks:[{text:'确定主题',done:true},{text:'拟定活动流程',done:false}]},
      {id:'t2',title:'提交活动物料清单',projectId:'p1',priority:'q1',status:'todo',due:TODAY_STR,pomosEst:1,pomosDone:0,isToday:true,isTop3:true,subtasks:[]},
      {id:'t3',title:'整理本周阅读笔记',projectId:'p3',priority:'q2',status:'todo',due:tomorrow,pomosEst:2,pomosDone:0,isToday:true,isTop3:true,subtasks:[]},
      {id:'t4',title:'规划下周采购',projectId:'p2',priority:'q3',status:'todo',due:upcoming,pomosEst:1,pomosDone:0,isToday:false,subtasks:[]},
      {id:'t5',title:'完成活动议程草稿',projectId:'p1',priority:'q2',status:'done',due:yesterday,doneAt:yesterday,pomosEst:2,pomosDone:2,isToday:false,subtasks:[]},
      {id:'t6',title:'归档上周阅读记录',projectId:'p3',priority:'q4',status:'todo',due:yesterday,pomosEst:1,pomosDone:0,isToday:false,subtasks:[]}
    ],
    schedules: [
      {id:'s1',title:'活动提纲工作时段',date:TODAY_STR,start:'09:00',end:'10:30',type:'deep',repeat:'none',done:true,note:'先列出讨论主题'},
      {id:'s2',title:'活动筹备会',date:TODAY_STR,start:'14:00',end:'15:00',type:'meeting',repeat:'none',done:false,note:'核对分工和流程'},
      {id:'s3',title:'晚间阅读',date:TODAY_STR,start:'19:30',end:'20:00',type:'review',repeat:'daily',done:false,note:''},
      {id:'s4',title:'每周整理',date:tomorrow,start:'10:00',end:'10:30',type:'life',repeat:'weekly',done:false,note:''}
    ],
    inbox: [
      {id:'i1',text:'试用快速录入，把这个想法转成任务',createdAt:TODAY_STR},
      {id:'i2',text:'给活动准备一份会后反馈表',createdAt:yesterday}
    ],
    notes: [
      {id:'n1',title:'演示活动备忘',content:'场地布置、签到、讨论和会后反馈。请按实际使用需要编辑或删除。',updatedAt:TODAY_STR},
      {id:'n2',title:'快速录入示例',content:'准备活动提纲 @明天 #示例项目 50m !!',updatedAt:yesterday}
    ],
    habits: [
      {id:'h1',name:'阅读 20 分钟',emoji:'📖',target:30,log:{[yesterday]:true,[TODAY_STR]:true},createdAt:yesterday},
      {id:'h2',name:'记录简短复盘',emoji:'📝',target:30,log:{[yesterday]:true},createdAt:yesterday}
    ],
    mood: {[yesterday]:4,[TODAY_STR]:4},
    goals: [
      {id:'g1',title:'举办一次演示读书活动',why:'练习活动筹备和复盘',due:upcoming,kr:[{text:'确认活动议程',done:true},{text:'准备讨论材料',done:false},{text:'收集会后反馈',done:false}],createdAt:yesterday}
    ],
    countdowns: [
      {id:'c1',title:'示例活动日',date:upcoming}
    ],
    pomo: {mode:'focus',secondsLeft:POMO_FOCUS,running:false,activeTaskId:'t1',completedToday:1,completedDate:TODAY_STR,totalCompleted:3},
    reviews: {[yesterday]:'议程草稿已完成，下次筹备会确认材料和分工。'},
    settings: {theme:'light',accent:'',wp:'none',remind:{on:true,hour:18,snooze:'',shown:''},petOff:''},
    ui: {view:'lobby',sbCollapsed:false,lobbyMode:'day',activeDate:TODAY_STR,taskView:'list',filterProject:'all',filterQuad:'all',reviewMode:'day',reviewDate:TODAY_STR,calMon:TODAY_STR.slice(0,7),calSel:TODAY_STR}
  };
}
