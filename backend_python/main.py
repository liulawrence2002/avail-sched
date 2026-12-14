import uuid
import secrets
from datetime import datetime
from typing import List, Optional
from fastapi import FastAPI, Depends, HTTPException, Query, Response, status
from fastapi.middleware.cors import CORSMiddleware
from sqlmodel import Session, select
from icalendar import Calendar, Event as ICalEvent

from database import create_db_and_tables, get_session
from models import (
    Event, Participant, AvailabilityItem, EventComment, EventNote,
    CreateEventRequest, CreateEventResponse, EventDetailResponse, StatsDto,
    FinalSelectionDto, JoinParticipantRequest, JoinParticipantResponse,
    PutAvailabilityRequest, ParticipantAvailabilityResponse, AvailabilityItemDto,
    ResultsResponse, FinalizeEventRequest, EventCommentResponse, CreateCommentRequest,
    EventSummaryResponse, LookupEventsRequest
)
from scoring import generate_candidate_slots_utc, calculate_results

app = FastAPI(
    title="Goblin Scheduler API (Python)",
    version="1.0.0",
    description="Fast, zero-config Python backend for Goblin Scheduler."
)

# Enable CORS for frontend dev server
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

@app.on_event("startup")
def on_startup():
    create_db_and_tables()

@app.get("/actuator/health")
def health_check():
    return {"status": "UP"}


# --- Event Operations ---

@app.post("/api/events", response_model=CreateEventResponse)
def create_event(req: CreateEventRequest, db: Session = Depends(get_session)):
    public_id = f"evt_{uuid.uuid4().hex[:12]}"
    host_token = f"host_{uuid.uuid4().hex[:16]}"
    
    event = Event(
        public_id=public_id,
        host_token=host_token,
        title=req.title,
        description=req.description,
        timezone=req.timezone,
        slot_minutes=req.slotMinutes,
        duration_minutes=req.durationMinutes,
        start_date=req.startDate,
        end_date=req.endDate,
        daily_start_time=req.dailyStartTime,
        daily_end_time=req.dailyEndTime,
        location=req.location,
        meeting_url=req.meetingUrl,
        results_visibility=req.resultsVisibility or "ALL",
        deadline=req.deadline,
        auto_finalize=req.autoFinalize or False,
        agent_enabled=req.agentEnabled or False
    )
    
    db.add(event)
    db.commit()
    db.refresh(event)
    
    return CreateEventResponse(
        publicId=public_id,
        hostToken=host_token,
        hostLink=f"/h/{host_token}"
    )

@app.get("/api/events/{publicId}", response_model=EventDetailResponse)
def get_event(publicId: str, db: Session = Depends(get_session)):
    statement = select(Event).where(Event.public_id == publicId)
    event = db.exec(statement).first()
    if not event:
        raise HTTPException(status_code=404, detail="Event not found")
        
    event.view_count += 1
    db.add(event)
    db.commit()
    
    candidate_slots = generate_candidate_slots_utc(event)
    
    respondents = [p for p in event.participants if p.availabilities]
    
    final_sel = None
    if event.final_slot_start_utc:
        final_sel = FinalSelectionDto(
            slotStartUtc=event.final_slot_start_utc,
            finalizedAt=event.finalized_at
        )

    return EventDetailResponse(
        publicId=event.public_id,
        title=event.title,
        description=event.description,
        timezone=event.timezone,
        slotMinutes=event.slot_minutes,
        durationMinutes=event.duration_minutes,
        startDate=event.start_date,
        endDate=event.end_date,
        dailyStartTime=event.daily_start_time,
        dailyEndTime=event.daily_end_time,
        location=event.location,
        meetingUrl=event.meeting_url,
        resultsVisibility=event.results_visibility,
        candidateSlotsUtc=candidate_slots,
        stats=StatsDto(
            viewCount=event.view_count,
            respondentCount=len(respondents)
        ),
        finalSelection=final_sel
    )

@app.post("/api/events/{publicId}/participants", response_model=JoinParticipantResponse)
def join_participant(publicId: str, req: JoinParticipantRequest, db: Session = Depends(get_session)):
    event = db.exec(select(Event).where(Event.public_id == publicId)).first()
    if not event:
        raise HTTPException(status_code=404, detail="Event not found")
        
    existing = db.exec(
        select(Participant)
        .where(Participant.event_id == event.id)
        .where(Participant.display_name == req.displayName)
    ).first()
    
    if existing:
        return JoinParticipantResponse(
            participantToken=existing.participant_token,
            participantLink=f"/e/{publicId}?part={existing.participant_token}",
            existingParticipant=True
        )
        
    p_token = f"part_{uuid.uuid4().hex[:16]}"
    new_p = Participant(
        event_id=event.id,
        participant_token=p_token,
        display_name=req.displayName,
        email=req.email
    )
    db.add(new_p)
    db.commit()
    db.refresh(new_p)
    
    return JoinParticipantResponse(
        participantToken=p_token,
        participantLink=f"/e/{publicId}?part={p_token}",
        existingParticipant=False
    )

@app.get("/api/events/{publicId}/participants/{token}/availability", response_model=ParticipantAvailabilityResponse)
def get_availability(publicId: str, token: str, db: Session = Depends(get_session)):
    p = db.exec(select(Participant).where(Participant.participant_token == token)).first()
    if not p:
        raise HTTPException(status_code=404, detail="Participant not found")
        
    items = [AvailabilityItemDto(slotStartUtc=a.slot_start_utc, weight=a.weight) for a in p.availabilities]
    return ParticipantAvailabilityResponse(
        displayName=p.display_name,
        email=p.email,
        items=items
    )

@app.put("/api/events/{publicId}/participants/{token}/availability")
def save_availability(publicId: str, token: str, req: PutAvailabilityRequest, db: Session = Depends(get_session)):
    p = db.exec(select(Participant).where(Participant.participant_token == token)).first()
    if not p:
        raise HTTPException(status_code=404, detail="Participant not found")
        
    # Delete existing items for participant
    for old_item in p.availabilities:
        db.delete(old_item)
    db.commit()
    
    # Add new items
    for item in req.items:
        new_avail = AvailabilityItem(
            participant_id=p.id,
            slot_start_utc=item.slotStartUtc,
            weight=item.weight
        )
        db.add(new_avail)
        
    db.commit()
    return {"status": "success"}

@app.get("/api/events/{publicId}/results", response_model=ResultsResponse)
def get_results(publicId: str, db: Session = Depends(get_session)):
    event = db.exec(select(Event).where(Event.public_id == publicId)).first()
    if not event:
        raise HTTPException(status_code=404, detail="Event not found")
        
    respondent_count, top_slots = calculate_results(event, event.participants)
    
    final_sel = None
    if event.final_slot_start_utc:
        final_sel = FinalSelectionDto(
            slotStartUtc=event.final_slot_start_utc,
            finalizedAt=event.finalized_at
        )

    return ResultsResponse(
        publicId=event.public_id,
        timezone=event.timezone,
        participantCount=len(event.participants),
        respondentCount=respondent_count,
        finalSelection=final_sel,
        participantDetailsVisible=True,
        topSlots=top_slots
    )

@app.post("/api/events/{publicId}/finalize")
def finalize_event(publicId: str, req: FinalizeEventRequest, hostToken: Optional[str] = Query(None), db: Session = Depends(get_session)):
    event = db.exec(select(Event).where(Event.public_id == publicId)).first()
    if not event:
        raise HTTPException(status_code=404, detail="Event not found")
        
    if hostToken and event.host_token != hostToken:
        raise HTTPException(status_code=403, detail="Unauthorized host token")
        
    event.final_slot_start_utc = req.slotStartUtc
    event.finalized_at = datetime.utcnow().isoformat()
    db.add(event)
    db.commit()
    
    return {"status": "success", "finalSlotStartUtc": req.slotStartUtc}

@app.get("/api/events/{publicId}/final.ics")
def get_ics(publicId: str, db: Session = Depends(get_session)):
    event = db.exec(select(Event).where(Event.public_id == publicId)).first()
    if not event or not event.final_slot_start_utc:
        raise HTTPException(status_code=404, detail="Finalized event not found")
        
    cal = Calendar()
    cal.add('prodid', '-//Goblin Scheduler Python//EN')
    cal.add('version', '2.0')

    site_event = ICalEvent()
    site_event.add('summary', event.title)
    if event.description:
        site_event.add('description', event.description)
    if event.location:
        site_event.add('location', event.location)

    try:
        dt_start = datetime.strptime(event.final_slot_start_utc, "%Y-%m-%dT%H:%M:%SZ")
        site_event.add('dtstart', dt_start)
    except Exception:
        pass

    cal.add_component(site_event)

    return Response(
        content=cal.to_ical(),
        media_type="text/calendar",
        headers={"Content-Disposition": f"attachment; filename=event_{publicId}.ics"}
    )

@app.get("/api/host/{hostToken}")
def get_host_workspace(hostToken: str, db: Session = Depends(get_session)):
    event = db.exec(select(Event).where(Event.host_token == hostToken)).first()
    if not event:
        raise HTTPException(status_code=404, detail="Host workspace not found")
        
    respondent_count, _ = calculate_results(event, event.participants)

    return {
        "event": EventDetailResponse(
            publicId=event.public_id,
            title=event.title,
            description=event.description,
            timezone=event.timezone,
            slotMinutes=event.slot_minutes,
            durationMinutes=event.duration_minutes,
            startDate=event.start_date,
            endDate=event.end_date,
            dailyStartTime=event.daily_start_time,
            dailyEndTime=event.daily_end_time,
            location=event.location,
            meetingUrl=event.meeting_url,
            resultsVisibility=event.results_visibility,
            candidateSlotsUtc=generate_candidate_slots_utc(event),
            stats=StatsDto(
                viewCount=event.view_count,
                respondentCount=respondent_count
            ),
            finalSelection=FinalSelectionDto(
                slotStartUtc=event.final_slot_start_utc,
                finalizedAt=event.finalized_at
            ) if event.final_slot_start_utc else None
        ),
        "participants": [
            {"id": p.id, "displayName": p.display_name, "email": p.email}
            for p in event.participants
        ]
    }

if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8080)
